"""Contracts for pinned selection metadata and deterministic regeneration."""

import hashlib
import json
import shutil
import tempfile
import unittest
from pathlib import Path

from tools.codegen.catalog import Catalog, CatalogSpec, Entry, build_catalogs, read_json
from tools.codegen.contacts import address_rows, format_fields, phone_rows
from tools.codegen.localization import render_tables
from tools.codegen.output import ROOT, OutputPlan
from tools.codegen.policy import CurrentData, expand_range, locale_parents
from tools.codegen.preferences import regional_rows
from tools.codegen.relations import build_relations
from tools.codegen.rust import literal
from tools.codegen.supplemental import build_supplemental, region_records, zone_records
from tools.codegen.unit_preferences import groups, preference_rows
from tools.codegen.units import build_units


class RangeTests(unittest.TestCase):
    def test_abbreviated_and_carried_ranges(self):
        self.assertEqual(expand_range("001~3"), {"001", "002", "003"})
        self.assertEqual(expand_range("Hans~t"), {"Hans", "Hant"})
        self.assertEqual(expand_range("az~bb"), {"az", "ba", "bb"})
        self.assertEqual(expand_range("en"), {"en"})

    def test_malformed_ranges_fail(self):
        for token in ("abc~", "~abc", "aa~aaa", "zz~aa", "aa~A", "a!~z"):
            with self.subTest(token=token), self.assertRaises(ValueError):
                expand_range(token)


class SelectionTests(unittest.TestCase):
    def _data_with_current_file(self, name: str, content: bytes) -> Path:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        data = Path(temporary.name)
        current = data / "current"
        shutil.copytree(ROOT / "data/current", current)
        (data / "iso").mkdir()
        shutil.copyfile(ROOT / "data/iso/iso_639-3.json", data / "iso/iso_639-3.json")
        (current / name).write_bytes(content)
        provenance = current / "provenance.json"
        metadata = json.loads(provenance.read_bytes())
        metadata["files"][name]["sha256"] = hashlib.sha256(content).hexdigest()
        provenance.write_text(json.dumps(metadata))
        return data

    def test_missing_validity_status_fails_before_filtering_regions(self):
        data = self._data_with_current_file(
            "region.xml",
            b'<supplementalData><idValidity>'
            b'<id type="region" idStatus="regular">DE US</id>'
            b'<id type="region">001 150 419</id>'
            b'</idValidity></supplementalData>',
        )
        with self.assertRaisesRegex(ValueError, "CLDR id .*attribute idStatus"):
            CurrentData(data)

    def test_missing_parent_attribute_reports_the_element_and_attribute(self):
        with tempfile.TemporaryDirectory() as temporary:
            data = Path(temporary)
            (data / "current").mkdir()
            (data / "current/supplementalData.xml").write_text(
                '<supplementalData><parentLocales><parentLocale locales="nn nb"/></parentLocales></supplementalData>'
            )
            with self.assertRaisesRegex(ValueError, "parentLocale.*attribute parent"):
                locale_parents(data)

    def test_modern_coverage_inherits_only_general_locale_parents(self):
        data = self._data_with_current_file("coverageLevels.txt", b"no ; modern\nzh_Hant ; modern\n")
        # nb and nn inherit from no generally. yue inherits from zh_Hant only for collation.
        self.assertEqual(CurrentData(data).languages, {"no", "nb", "nn", "zh"})

    def test_current_representations_and_excluded_components(self):
        policy = CurrentData(ROOT / "data")
        self.assertEqual(policy.language("eng"), "en")
        self.assertEqual(policy.language("fra"), "fr")
        self.assertIsNone(policy.language("fre"))
        self.assertIsNone(policy.language("iw"))
        self.assertTrue({"Latn", "Hans", "Hant"} <= policy.scripts)
        self.assertTrue({"Egyp", "Qaai", "Zinh"}.isdisjoint(policy.scripts))
        self.assertTrue({"EUR", "USD", "ZWG"} <= policy.currencies)
        self.assertTrue({"BGN", "XTS", "XXX", "XAU"}.isdisjoint(policy.currencies))
        self.assertEqual(policy.currency_regions["US"], ("USD",))
        self.assertEqual(policy.currency_regions["PA"], ("PAB", "USD"))
        self.assertEqual(policy.currency_regions["ZW"], ("USD", "ZWG"))
        self.assertEqual(policy.currency_regions["AQ"], ())

    def test_measurement_selection_requires_regular_codes_and_real_cldr_names(self):
        policy = CurrentData(ROOT / "data")
        units = build_units(ROOT / "data", policy)
        entries = {entry.code: entry for entry in units.entries}
        self.assertEqual(len(entries), 148)
        self.assertEqual(entries["meter"].name, "meters")
        self.assertEqual(entries["celsius"].metadata["category"], "temperature")
        self.assertNotIn("light-year", entries)
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "current").mkdir()
            (root / "current/units-en.xml").write_text("<ldml><units/></ldml>")
            (root / "current/unitPreferences.xml").write_bytes((ROOT / "data/current/unitPreferences.xml").read_bytes())
            with self.assertRaisesRegex(ValueError, "CLDR English unit name is unavailable"):
                build_units(root, policy)


class RelationshipTests(unittest.TestCase):
    @staticmethod
    def entry(code, **metadata):
        return Entry(code, code.replace("-", ""), code, code, (), metadata)

    def catalogs(self, subdivisions):
        return (
            Catalog(CatalogSpec("3166-1", "Countries", "code", "3166-1"),
                    (self.entry("CA"), self.entry("US"))),
            Catalog(CatalogSpec("4217", "Currencies", "code", "4217"),
                    (self.entry("CAD"), self.entry("USD"))),
            Catalog(CatalogSpec("3166-2", "Subdivisions", "code", "3166-2"), tuple(subdivisions)),
        )

    def test_parent_country_and_currency_relationships_are_typed_and_closed(self):
        parent = self.entry("US-AA", type="State")
        child = self.entry("US-BB", type="County", parent="US-AA")
        model = build_relations(self.catalogs([parent, child]), CurrentData(ROOT / "data"))
        self.assertEqual(model.country_roots["US"], (parent,))
        self.assertEqual(model.parents, (None, parent))
        self.assertEqual(model.children["US-AA"], (child,))
        self.assertEqual([entry.code for entry in model.country_currencies["US"]], ["USD"])
        self.assertEqual([entry.code for entry in model.currency_countries["CAD"]], ["CA"])

    def test_invalid_and_cyclic_subdivision_parents_fail_before_rendering(self):
        policy = CurrentData(ROOT / "data")
        cases = [
            [self.entry("ZZ-AA", type="State")],
            [self.entry("US-AA", type="State", parent="US-MISSING")],
            [self.entry("US-AA", type="State", parent="CA-BB"), self.entry("CA-BB", type="Province")],
            [self.entry("US-AA", type="State", parent="US-AA")],
            [self.entry("US-AA", type="State", parent="US-BB"), self.entry("US-BB", type="County", parent="US-AA")],
        ]
        for entries in cases:
            with self.subTest(codes=[entry.code for entry in entries]), self.assertRaises(ValueError):
                    build_relations(self.catalogs(entries), policy)


class SupplementalTests(unittest.TestCase):
    def test_sources_preserve_complete_relationships_and_country_defaults(self):
        data = ROOT / "data"
        policy = CurrentData(data)
        snapshot = read_json(data / "icu/english.json")
        catalogs = build_catalogs(data, policy, snapshot["catalogs"])
        countries = next(c for c in catalogs if c.spec.standard == "3166-1")
        preferences = dict(zip((e.code for e in countries.entries), regional_rows(data, countries)))
        self.assertEqual(preferences["US"]["firstDay"], "sun")
        self.assertEqual(preferences["GB"]["minDays"], "4")
        self.assertEqual(preferences["MM"]["temperature"], "metric")
        records = region_records(data)
        self.assertEqual(records["014"]["parent"], "202")
        self.assertEqual(records["202"]["parent"], "002")
        self.assertEqual(records["001"]["parent"], None)
        zones = zone_records(data)
        self.assertIn("US", zones["America/New_York"])
        self.assertEqual(zones["Etc/UTC"], ())
        for catalog in build_supplemental(data, snapshot):
            for field in ("code", "variant", "message_id"):
                self.assertEqual(len(catalog.entries), len({getattr(e, field) for e in catalog.entries}))

    def test_address_template_literals_and_new_landmark_fields_are_preserved(self):
        self.assertEqual(format_fields("%N%n%A%n%C %S %Z"), ["N", "A", "C", "S", "Z"])
        self.assertEqual(format_fields("%N%n%A%n%X%n%C%nGUERNSEY%n%Z"), ["N", "A", "X", "C", "Z"])
        with self.assertRaisesRegex(ValueError, "unknown address placeholder"):
            format_fields("%?")
        rows = address_rows(ROOT / "data")
        self.assertEqual(len(rows), 249)
        self.assertIn({"field": "C", "lang": "zh-HK", "label": "地區"}, rows["HK"]["label_overrides"])
        self.assertEqual(rows["MY"]["sublocality_name_type"], "village_township")
        self.assertTrue({"T", "F", "L"} <= set(rows["IN"]["fields"]))
        self.assertEqual(rows["SY"]["require"], "AC")

    def test_preference_rows_retain_order_mixed_units_and_world_defaults(self):
        data = ROOT / "data"
        height = next(g for g in groups(data) if g.get("usage") == "person-height")
        rows = preference_rows(height)
        self.assertEqual(rows["US"][0], (("foot", "inch"), 3.0, None))
        self.assertEqual(rows["001"][0][0], ("centimeter",))

    def test_phone_metadata_preserves_global_and_shared_calling_codes(self):
        phone = phone_rows(ROOT / "data")
        self.assertTrue(any(r.get("id") == "001" and r.get("countryCode") == "800" for r in phone))
        regions = {r.get("id"): r.get("countryCode") for r in phone if r.get("id") != "001"}
        self.assertEqual(regions["US"], regions["CA"])
        self.assertEqual(regions["KZ"], regions["RU"])

    def test_phone_metadata_requires_territory_id_and_calling_code(self):
        with tempfile.TemporaryDirectory() as temporary:
            data = Path(temporary)
            (data / "current").mkdir()
            source = data / "current/PhoneNumberMetadata.xml"
            for attributes, error in (
                ('id="CA"', "territory CA is missing countryCode"),
                ('id="CA" countryCode=""', "territory CA is missing countryCode"),
                ('countryCode="1"', "territory #2 is missing id"),
                ('id="CA" countryCode="0"', "territory CA has invalid telephone calling code: 0"),
                ('id="CA" countryCode="01"', "territory CA has invalid telephone calling code: 01"),
                ('id="CA" countryCode="１２"', "territory CA has invalid telephone calling code: １２"),
                ('id="CA" countryCode="1000"', "territory CA has invalid telephone calling code: 1000"),
            ):
                with self.subTest(attributes=attributes):
                    source.write_text(
                        '<territories><territory id="001" countryCode="800"/>'
                        f'<territory {attributes}/></territories>', encoding="utf-8",
                    )
                    with self.assertRaisesRegex(ValueError, error):
                        phone_rows(data)


class OutputTests(unittest.TestCase):
    def test_check_reports_every_difference_without_writing(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            existing, missing = root / "existing.rs", root / "nested/missing.rs"
            existing.write_text("old\n", encoding="utf-8")
            plan = OutputPlan()
            plan.add(existing, "new\n")
            plan.add(missing, "generated\n")
            self.assertEqual(plan.apply(check=True), [existing, missing])
            self.assertEqual(existing.read_text(encoding="utf-8"), "old\n")
            self.assertFalse(missing.parent.exists())
            self.assertEqual(plan.apply(check=False), [existing, missing])
            self.assertEqual(existing.read_text(encoding="utf-8"), "new\n")
            self.assertEqual(missing.read_text(encoding="utf-8"), "generated\n")
            self.assertEqual(plan.apply(check=True), [])

    def test_duplicate_outputs_are_rejected(self):
        plan = OutputPlan()
        plan.add(Path("catalog.rs"), "first")
        with self.assertRaises(ValueError):
            plan.add(Path("catalog.rs"), "second")

    def test_imported_snapshots_preserve_the_bytes_used_for_checksums(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "source.json"
            source = b'{\r\n  "name": "Source"\r\n}\r\n'
            plan = OutputPlan()
            plan.add(path, source)
            plan.apply(check=False)
            self.assertEqual(path.read_bytes(), source)
            self.assertEqual(plan.apply(check=True), [])

    def test_rust_literals_preserve_unicode_and_escape_rust_syntax(self):
        self.assertEqual(literal('quote " slash \\ newline\n tab\t'), '"quote \\" slash \\\\ newline\\n tab\\t"')
        self.assertEqual(literal("日本語\x01\x7f"), '"日本語\\u{1}\\u{7f}"')
        with self.assertRaises(ValueError):
            literal("\ud800")

    def test_catalog_label_offsets_count_utf8_bytes(self):
        targets = {"en-US": {}, "fr-FR": {}, "ja-JP": {}}
        translated = {
            "fr-FR": {"3166-1": ("3166-1", {"iso-3166-1-FR": "France", "iso-3166-1-GB": "Royaume-Uni"})},
            "ja-JP": {"3166-1": ("3166-1", {"iso-3166-1-FR": "フランス"})},
        }
        index, tables = render_tables(targets, translated)
        first = "iso-3166-1-FR\t\tFrance\tフランス\n".encode()
        second = b"iso-3166-1-GB\t\tRoyaume-Uni\n"
        self.assertEqual(tables, {"3166-1.tsv": first + second})
        self.assertIn(f"offsets: &[0, {len(first)}]", index)


if __name__ == "__main__":
    unittest.main()
