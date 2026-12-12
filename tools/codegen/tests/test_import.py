"""Check ISO snapshot provenance against a real local Git checkout."""

import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from tools.codegen import __main__ as codegen
from tools.codegen.localization import validate_inputs


class IsoImportTests(unittest.TestCase):
    def test_localization_inputs_must_match_the_iso_snapshot(self):
        current = json.loads((codegen.DATA / "current/provenance.json").read_bytes())
        registry = json.loads((codegen.DATA / "registries/provenance.json").read_bytes())
        validate_inputs(codegen.DATA, registry, current)
        for name in ("catalog-gettext.zip", "iso_639-5.json"):
            with self.subTest(name=name):
                files = registry["files"].copy()
                files[name] = {**files[name], "revision": "0" * 40}
                with self.assertRaisesRegex(ValueError, f"{name} must match the pinned iso-codes revision"):
                    validate_inputs(codegen.DATA, {"files": files}, current)

    def test_import_uses_committed_files_even_in_a_modified_checkout(self):
        with tempfile.TemporaryDirectory() as temporary:
            checkout = Path(temporary) / "checkout"
            data = Path(temporary) / "output"
            (checkout / "data").mkdir(parents=True)
            (data / "registries").mkdir(parents=True)
            (data / "localization").mkdir()
            (data / "registries/provenance.json").write_bytes(b'{"files": {}}')
            (data / "localization/targets.json").write_bytes(b'{"en-US": {}}')
            sources = {spec.source for spec in codegen.SPECS} - {"finite"}
            for source in sources | {"639-5"}:
                (checkout / "data" / f"iso_{source}.json").write_bytes(b"{}\r\n")

            def git(*args):
                return subprocess.check_output(["git", *args], cwd=checkout).strip()

            git("init", "-q")
            git("config", "core.autocrlf", "false")
            git("add", "data")
            git("-c", "user.name=Fixture", "-c", "user.email=test@example.org",
                "commit", "--no-gpg-sign", "-qm", "Snapshot")
            revision = git("rev-parse", "HEAD").decode()
            (checkout / "data/iso_4217.json").write_bytes(b'{"local": true}')
            (checkout / "iso_3166-2").mkdir()
            (checkout / "iso_3166-2/en.po").write_bytes(b"untracked draft")
            codegen.import_iso(checkout, data)
            registry = json.loads((data / "registries/provenance.json").read_bytes())
            gettext = registry["files"]["catalog-gettext.zip"]
            self.assertEqual(gettext["revision"], revision)
            self.assertEqual(gettext["source_sha256"], {})
            provenance = json.loads((data / "iso/provenance.json").read_bytes())
            self.assertEqual(provenance["revision"], revision)
            self.assertEqual((data / "iso/iso_4217.json").read_bytes(), b"{}\r\n")
