from pathlib import Path
import tempfile
import unittest

from tools.codegen.releases import (
    BY_NAME, cldr_archive_url, cldr_tag, jiff_tz, libphonenumber_tag, phonenumber_metadata,
    tz_tag, verify_agreement, verify_cldr_archives, verify_pins,
)


def pins(revision: str) -> dict:
    return {
        "cldr": {"version": "49.0.0", "tag": "release-49", "revision": revision},
        "tz": {"version": "2026e", "tag": "2026e", "revision": revision},
        "libphonenumber": {"version": "9.0.33", "tag": "v9.0.33", "revision": revision},
    }


class ReleasePinTest(unittest.TestCase):
    def test_jiff_tz_reads_both_bundled_release_formats(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            package = {"name": "jiff-tzdb", "manifest_path": str(root / "Cargo.toml")}
            source = root / "tzname.rs"
            for version, declaration in [
                ("0.1.10", 'pub(super) static VERSION: Option<&str> = Some(r"2026f");'),
                ("1.0.0", 'pub(super) static VERSION: &str = "2026f";'),
            ]:
                with self.subTest(version=version):
                    source.write_text(declaration, encoding="utf-8")
                    self.assertEqual(jiff_tz([dict(package, version=version)]), {"2026f"})
            for declaration in [
                'pub(super) static VERSION: Option<&str> = None;',
                'pub(super) static VERSION: &str = "invalid";',
                'pub(super) static OTHER_VERSION: &str = "2026f";',
            ]:
                with self.subTest(declaration=declaration):
                    source.write_text(declaration, encoding="utf-8")
                    with self.assertRaises(ValueError):
                        jiff_tz([dict(package, version="1.0.0")])

    def test_versions_map_to_release_tags(self):
        self.assertEqual(cldr_tag("49.0.0"), "release-49")
        self.assertEqual(cldr_tag("48.2.0"), "release-48-2")
        self.assertEqual(cldr_tag("47.0.1"), "release-47-0-1")
        self.assertEqual(tz_tag("2026e"), "2026e")
        self.assertEqual(libphonenumber_tag("9.0.33"), "v9.0.33")
        for tag, version in ((cldr_tag, "49"), (tz_tag, "2026"), (libphonenumber_tag, "9.0")):
            with self.assertRaises(ValueError):
                tag(version)

    def test_every_released_input_uses_its_pinned_commit(self):
        revision = "a" * 40
        provenance = {
            "release": "49.0.0", "revision": revision,
            "releases": pins(revision),
            "files": {
                "supplementalData.xml": {"url": BY_NAME["cldr"].raw + revision + "/common/supplementalData.xml"},
                "zone.tab": {"url": BY_NAME["tz"].raw + revision + "/zone.tab"},
                "addresses.json": {"url": "https://www.gstatic.com/addresses/{country}"},
            },
        }
        self.assertEqual(verify_pins(provenance)["tz"]["tag"], "2026e")
        provenance["files"]["zone1970.tab"] = {"url": BY_NAME["tz"].raw + "b" * 40 + "/zone1970.tab"}
        with self.assertRaisesRegex(ValueError, "not pinned to tz"):
            verify_pins(provenance)
        del provenance["files"]["zone1970.tab"]
        provenance["releases"]["cldr"]["tag"] = "release-48"
        with self.assertRaisesRegex(ValueError, "does not name"):
            verify_pins(provenance)
        del provenance["releases"]["cldr"]
        with self.assertRaisesRegex(ValueError, "must cover"):
            verify_pins(provenance)

    def test_cldr_archive_inputs_share_the_tagged_release_and_checksum(self):
        entry = {"release": "49.0.0", "url": cldr_archive_url("49.0.0"), "source_archive_sha256": "1" * 64}
        files = {key: entry.copy() for key in ("numbering-locales.zip", "numberingSystems.xml",
                                               "catalog-subdivisions.zip")}
        verify_cldr_archives({"files": files}, "49.0.0")
        files["catalog-subdivisions.zip"]["source_archive_sha256"] = "2" * 64
        with self.assertRaisesRegex(ValueError, "CLDR registry inputs"):
            verify_cldr_archives({"files": files}, "49.0.0")

    def test_pins_must_equal_the_releases_bundled_by_locked_crates(self):
        packages = [
            {"name": "icu_time_data", "version": "2.4.0", "metadata": {"sources": {"cldr": {"tagged": "49.0.0"}}}},
            {"name": "phonenumber", "version": "0.3.10+9.0.33", "metadata": None},
        ]
        self.assertEqual(phonenumber_metadata(packages), {"9.0.33"})
        with self.assertRaisesRegex(ValueError, r"tz 2026e differs from jiff-tzdb \(none\)"):
            verify_agreement(pins("a" * 40), packages)
        bad = pins("a" * 40)
        bad["cldr"]["version"] = "48.2.0"
        with self.assertRaisesRegex(ValueError, "pinned cldr 48.2.0 differs"):
            verify_agreement(bad, packages)


if __name__ == "__main__":
    unittest.main()
