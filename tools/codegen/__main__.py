"""Generate typed catalogs from pinned ISO/CLDR inputs, ICU4X names, and upstream registries."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from ..import_catalog_localization import import_gettext, iso_revision
from .catalog import SPECS, build_catalogs, read_json, verify_sources
from .output import ROOT, OutputPlan
from .rust import format_rust
from .policy import CurrentData
from .relations import build_relations
from .units import build_units
from .supplemental import name_requests, build_supplemental
from . import render
from . import render_supplemental
from .preferences import render_regional
from .unit_preferences import build_usage_catalog, render as render_unit_preferences
from .language_relations import render as render_language_relations
from . import contacts, localization, releases
from . import numbering, registries, paper, language_groups, locations, trade, iban

DATA = ROOT / "data"
TYPES = ROOT / "crates/iso-types"
MACROS = ROOT / "crates/iso-types-macros"
FTL = TYPES / "i18n/en/iso-types"


def import_iso(checkout: Path, data: Path = DATA) -> None:
    revision = iso_revision(checkout)
    sources = sorted({spec.source for spec in SPECS} - {"finite"})
    plan = OutputPlan()
    hashes = {}
    for source in sources:
        name = f"iso_{source}.json"
        content = subprocess.check_output(
            ["git", "-C", str(checkout), "show", f"{revision}:data/{name}"],
        )
        json.loads(content)
        plan.add(data / "iso" / name, content)
        hashes[name] = hashlib.sha256(content).hexdigest()
    provenance = {
        "source": "https://salsa.debian.org/iso-codes-team/iso-codes",
        "revision": revision,
        "sha256": hashes,
    }
    plan.add(data / "iso/provenance.json", json.dumps(provenance, indent=2) + "\n")
    registry_path = data / "registries/provenance.json"
    registry = read_json(registry_path)
    import_gettext(data, checkout, localization.targets(data), registry, plan, revision=revision)
    plan.add(registry_path, json.dumps(registry, ensure_ascii=False, indent=2) + "\n")
    plan.apply(check=False)


def verify_releases(current: dict, registry: dict) -> None:
    pins = releases.verify_pins(current)
    releases.verify_agreement(pins, releases.locked_packages(ROOT))
    releases.verify_cldr_archives(registry, pins["cldr"]["version"])


def generate(*, check: bool) -> None:
    verify_sources(DATA)
    registry = registries.verify_sources(DATA)
    policy = CurrentData(DATA)
    verify_releases(policy.provenance, registry)
    localization.validate_inputs(DATA, registry, policy.provenance)
    supplemental = name_requests(DATA)
    snapshot = extract_icu("--stdout", supplemental)
    catalogs = build_catalogs(DATA, policy, snapshot["catalogs"])
    relations = build_relations(catalogs, policy)
    catalogs += (build_units(DATA, policy),)
    catalogs += build_supplemental(DATA, snapshot)
    catalogs += (build_usage_catalog(DATA),)
    catalogs += contacts.build_catalogs(DATA)
    number_catalog = numbering.build_catalog(DATA, policy)
    catalogs += (number_catalog,)
    paper_catalog = paper.build_catalog(DATA)
    group_catalog = language_groups.build_catalog(DATA)
    catalogs += (paper_catalog, group_catalog)
    catalogs += trade.build_catalogs(DATA)
    configured = localization.targets(DATA)
    localized = extract_icu("--localized", {
        **supplemental,
        "locales": [tag for tag in configured if tag != "en-US"],
        "catalogs": {
            catalog.spec.standard: [entry.code for entry in catalog.entries]
            for catalog in catalogs if catalog.spec.standard in localization.ICU_CATALOGS
        },
    })
    translations, coverage = localization.build(DATA, catalogs, localized, configured)
    plan = OutputPlan()
    plan.add(DATA / "icu/english.json", json.dumps(snapshot, ensure_ascii=False, indent=2) + "\n")
    plan.add(DATA / "localization/coverage.json", json.dumps(coverage, indent=2) + "\n")
    plan.add(TYPES / "src/catalogs.rs", format_rust(render.catalog_modules(catalogs)))
    for catalog in catalogs:
        plan.add(TYPES / "src/catalogs" / f"{catalog.spec.module}.rs", format_rust(render.catalog_rust(catalog, snapshot["currency_fractions"])))
        if catalog.spec.authority == "Fluent":
            plan.add(FTL / f"{catalog.spec.standard}.ftl", render.fluent_resource(catalog))
    plan.add(MACROS / "src/catalog/data.json", render.macro_data(catalogs))
    plan.add(TYPES / "src/i18n/resources.rs", format_rust(render.fluent_registration(catalogs)))
    label_index, label_tables = localization.render_tables(configured, translations)
    plan.add(TYPES / "src/i18n/labels.rs", format_rust(label_index))
    for name, table in label_tables.items():
        plan.add(TYPES / "src/i18n/labels" / name, table)
    plan.add(TYPES / "src/geography.rs", format_rust(render.geography(relations)))
    plan.add(TYPES / "src/supplemental.rs", format_rust(render_supplemental.render(DATA, catalogs)))
    plan.add(TYPES / "src/regional/data.rs", format_rust(render_regional(DATA, relations.countries)))
    plan.add(TYPES / "src/unit_preferences/data.rs", format_rust(render_unit_preferences(DATA, catalogs)))
    plan.add(TYPES / "src/language_relations/data.rs", format_rust(render_language_relations(DATA, policy, catalogs)))
    plan.add(TYPES / "src/telephone/data.rs", format_rust(contacts.render_phones(DATA, catalogs)))
    plan.add(TYPES / "src/address/data.rs", format_rust(contacts.render_addresses(DATA, catalogs)))
    plan.add(TYPES / "src/numbering/data.rs", format_rust(numbering.render(DATA, policy, number_catalog)))
    plan.add(TYPES / "src/paper.rs", format_rust(paper.render(DATA, paper_catalog)))
    plan.add(TYPES / "src/language_groups.rs", format_rust(language_groups.render(DATA, group_catalog)))
    plan.add(TYPES / "src/trade.rs", format_rust(trade.render(DATA, catalogs)))
    plan.add(TYPES / "src/iban/data.rs", format_rust(iban.render(DATA, relations.countries)))
    location_index, location_data = locations.render(DATA, relations.countries)
    location_root = ROOT / "crates/iso-types-locations"
    plan.add(location_root / "src/data.rs", format_rust(location_index))
    plan.add(location_root / "src/directory.tsv", location_data)
    scope = format_rust(policy.rust_locale_policy())
    for crate in (TYPES, MACROS):
        plan.add(crate / "src/locale/scope.rs", scope)
    for crate in (TYPES, MACROS, location_root):
        for name in ("NOTICE", "LICENSE-APACHE", "LICENSE-MIT", "LICENSE-LGPL-2.1", "LICENSE-UNICODE", "LICENSE-CC-BY-4.0"):
            plan.add(crate / name, (ROOT / name).read_text(encoding="utf-8"))
    changed = plan.apply(check=check)
    if check and changed:
        paths = "\n".join(f"  {path.relative_to(ROOT)}" for path in changed)
        raise ValueError(f"generated output differs:\n{paths}\nRun python3 -m tools.codegen to regenerate.")
    count = sum(len(catalog.entries) for catalog in catalogs)
    print(f"{len(catalogs)} catalogs, {count} current codes verified; {len(changed)} files updated")


def extract_icu(mode: str, requests: dict) -> dict:
    command = ["cargo", "run", "--quiet", "-p", "iso-types-icu-data", "--locked", "--", mode]
    extracted = subprocess.run(command, cwd=ROOT, check=True, capture_output=True, encoding="utf-8",
                               input=json.dumps(requests))
    return json.loads(extracted.stdout)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="verify all generated outputs without writing")
    mode.add_argument("--check-releases", action="store_true", help="verify input pins against locked runtime releases")
    mode.add_argument("--import-data", type=Path, metavar="CHECKOUT", help="import the committed HEAD of an iso-codes checkout before generation")
    args = parser.parse_args()
    try:
        if args.check_releases:
            verify_releases(read_json(DATA / "current/provenance.json"),
                            read_json(DATA / "registries/provenance.json"))
            print("CLDR, IANA tz, and libphonenumber pins match the locked runtime data")
            return 0
        if args.import_data is not None:
            import_iso(args.import_data)
        generate(check=args.check)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"codegen: {error}", file=sys.stderr)
        if isinstance(error, subprocess.CalledProcessError) and error.stderr:
            print(error.stderr, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
