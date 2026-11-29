"""Refresh pinned upstream data to the releases bundled by the locked crates."""

import argparse
from datetime import date
from io import BytesIO
import json
from pathlib import Path
import re
import shutil
import tempfile
from urllib.request import urlopen
from zipfile import ZipFile

from .codegen import localization, releases
from .codegen.catalog import read_json
from .codegen.output import ROOT, OutputPlan
from .codegen.policy import CurrentData, locale_parents
from .import_catalog_localization import archive, digest, import_subdivisions


def download(url: str) -> bytes:
    with urlopen(url, timeout=60) as response:
        return response.read()


def refresh_current(data, source, upstream, version, plan, retrieved):
    tag = upstream.tag(version)
    revision = releases.resolve(upstream, tag)
    for name, entry in source["files"].items():
        if not entry["url"].startswith(upstream.raw):
            continue
        relative = entry["url"].removeprefix(upstream.raw).split("/", 1)[1]
        url = f"{upstream.raw}{revision}/{relative}"
        contents = download(url)
        plan.add(data / "current" / name, contents)
        entry.update(url=url, sha256=digest(contents), retrieved=retrieved)
    source.setdefault("releases", {})[upstream.name] = {
        "version": version, "tag": tag, "revision": revision, "retrieved": retrieved,
    }
    if upstream.name == "cldr":
        source.update(release=version, revision=revision)
    print(f"{upstream.name} {version} ({revision})")


def refresh_cldr_archives(data, source, registry, core, plan, retrieved):
    # Resolve locale selection against the incoming data before changing tracked files.
    with tempfile.TemporaryDirectory(prefix="iso-types-cldr-") as temporary:
        staged = Path(temporary)
        shutil.copytree(data / "iso", staged / "iso")
        (staged / "current").mkdir()
        for name in source["files"]:
            path = data / "current" / name
            contents = plan.files[path] if path in plan.files else path.read_bytes()
            (staged / "current" / name).write_bytes(contents)
        (staged / "current/provenance.json").write_text(json.dumps(source), encoding="utf-8")
        policy = CurrentData(staged)
        parents = locale_parents(staged)

    configured = localization.targets(data)
    target_parents = {
        parent for tag, options in configured.items()
        for parent in localization.locale_chain(localization.cldr_locale(tag, options), parents)
    }
    version = source["release"]
    directory = releases.cldr_tag(version).removeprefix("release-").replace("-", ".")
    with ZipFile(BytesIO(core)) as cldr:
        dtd = cldr.read("common/dtd/ldml.dtd").decode()
        if not re.search(r'cldrVersion\s+CDATA\s+#FIXED\s+"' + re.escape(directory) + '"', dtd):
            raise ValueError(f"core.zip is not from CLDR {version}")
        candidates = {
            Path(name).stem: name for name in cldr.namelist()
            if name.startswith("common/main/") and name.endswith(".xml")
        }
        locales = {"root", *target_parents}
        for locale in candidates:
            if locale.split("_", 1)[0] in policy.languages:
                locales.update(localization.locale_chain(locale, parents))
        main = archive({candidates[locale]: cldr.read(candidates[locale])
                        for locale in locales if locale in candidates})
        numbering_member = "common/supplemental/numberingSystems.xml"
        numbers = cldr.read(numbering_member)

    files = registry["files"]
    for name, output in (("numbering-locales.zip", main), ("numberingSystems.xml", numbers)):
        plan.add(data / "registries" / name, output)
        files[name].update(url=releases.cldr_archive_url(version), release=version,
                           retrieved=retrieved, sha256=digest(output),
                           source_archive_sha256=digest(core))
    files["numbering-locales.zip"]["selection"] = (
        "Complete common/main XML files for current/common languages and catalog locale chains."
    )
    import_subdivisions(data, core, configured, registry, plan, parents=parents)
    files["catalog-subdivisions.zip"]["retrieved"] = retrieved


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("upstream", choices=[*releases.BY_NAME, "all"])
    parser.add_argument("--cldr-archive", type=Path, help="local copy of the locked CLDR release's core.zip")
    args = parser.parse_args()
    if args.cldr_archive and args.upstream not in {"cldr", "all"}:
        parser.error("--cldr-archive requires refreshing CLDR")
    data = ROOT / "data"
    source_path = data / "current/provenance.json"
    registry_path = data / "registries/provenance.json"
    source = read_json(source_path)
    registry = read_json(registry_path)
    packages = releases.locked_packages(ROOT)
    selected = releases.UPSTREAMS if args.upstream == "all" else [releases.BY_NAME[args.upstream]]
    retrieved = date.today().isoformat()
    plan = OutputPlan()
    for upstream in selected:
        versions = upstream.bundled(packages)
        if len(versions) != 1:
            raise ValueError(f"{upstream.bundled_by} must identify one release, found {sorted(versions)}")
        version = next(iter(versions))
        refresh_current(data, source, upstream, version, plan, retrieved)
    if args.upstream in {"cldr", "all"}:
        core = (args.cldr_archive.read_bytes() if args.cldr_archive
                else download(releases.cldr_archive_url(source["release"])))
        refresh_cldr_archives(data, source, registry, core, plan, retrieved)
        plan.add(registry_path, json.dumps(registry, indent=2, ensure_ascii=False) + "\n")
    releases.verify_pins(source)
    releases.verify_cldr_archives(registry, source["release"])
    plan.add(source_path, json.dumps(source, indent=2, ensure_ascii=False) + "\n")
    plan.apply(check=False)


if __name__ == "__main__":
    main()
