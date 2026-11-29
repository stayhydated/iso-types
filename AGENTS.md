# Working in iso-types

Use the fff MCP tools for all file search operations.

Start with `just --list`. Use the pinned Rust toolchain for workspace builds and
Python 3.10 or newer for code generation. The public crates support Rust 1.100.

## Releases and public documentation

Update the shared package version and the three versioned local dependencies in
`Cargo.toml` together. Refresh `Cargo.lock` with Cargo and validate with
`--locked`. The consumer fixture and ICU extractor use their own internal
versions. Use `just package` to verify the public archives without uploading.

The root README helps readers choose a crate. Member READMEs own their complete
feature tables. Put application workflows in the workspace book under
`book/src/`. When changing an API or feature, update the affected example,
feature row, and book instructions. Use `cargo xtask build book` to render the
workspace book.

## Ownership

| Surface | Owner |
| --- | --- |
| Public ISO contract and errors | `crates/iso-types/src/code.rs`; exports in `src/lib.rs`. |
| Catalog enums and tables | Generated `crates/iso-types/src/catalogs.rs` and `src/catalogs/`. |
| ICU conversions | `crates/iso-types/src/icu.rs`. |
| Country, subdivision, and currency relationships | Generated `crates/iso-types/src/geography.rs`; model validation in `tools/codegen/relations.py`. |
| Common measurement units | Generated `src/catalogs/measurement_unit.rs`; selection in `tools/codegen/units.py`; ICU conversions in `src/measurement.rs`. |
| Time zones and UN M49 regions | `tools/codegen/supplemental.py` and `render_supplemental.py`; generated `src/supplemental.rs`; Jiff/ICU integration in `src/time_zone.rs`. |
| Country preferences and preferred units | `tools/codegen/preferences.py` and `unit_preferences.py`; runtime types in `src/regional.rs` and `src/unit_preferences.rs`. |
| Language relationships | `tools/codegen/language_relations.py`; generated `src/language_relations/data.rs`; ICU directionality in `src/language_relations.rs`. |
| Telephone and postal metadata | `tools/codegen/contacts.py`; generated tables under `src/telephone/` and `src/address/`; parser adapters and schema APIs in the parent modules. |
| Numbering systems and defaults | `tools/codegen/numbering.py`; runtime lookup in `src/numbering.rs`. |
| Paper, language groups, and trade catalogs | `tools/codegen/paper.py`, `language_groups.py`, and `trade.py`; generated facade metadata. |
| IBAN and MIC | Registered IBAN generation in `tools/codegen/iban.py`; validation in `src/iban.rs`; application-supplied MIC CSV import in `src/markets.rs`. |
| UN/LOCODE directory | `tools/codegen/locations.py`; separately packaged `crates/iso-types-locations`. |
| Locale parsing and English names | `crates/iso-types/src/locale.rs`. |
| Catalog and locale labels | `crates/iso-types/src/i18n.rs`; catalog targets in `data/localization/targets.json`. |
| Macro input conventions | `crates/iso-types-macros/src/enum_input.rs`. |
| Catalog subset expansion | `crates/iso-types-macros/src/catalog/`: cached data, validated model, and token emission. |
| Configured locale expansion | `crates/iso-types-macros/src/locale/`: validated model and token emission. |
| Real consumer tests | `tests/locale-consumer`: renamed dependency, custom inventory, locale switching, conversions, and macro hygiene. |
| ICU snapshot extraction | `tools/icu-data`: pinned compiled providers. |
| Data selection and generation | `tools/codegen`: catalogs, current policy, Rust rendering, and output verification. |
| Interactive Dioxus examples | `web/src/examples/`; shared controls in `web/src/components.rs`; messages and assets owned by `web/`. |
| GitHub Pages site and artifacts | `web/src/site.rs` and its route manifest; `xtask/` assembles shared-powered book, LLM exports, and Dioxus outputs. |

Paths in a crate's row are relative to that crate where the prefix is omitted.
Generated `src/locale/scope.rs` files carry the same selection policy into
`iso-types` and `iso-types-macros`. The macro crate selects values with the
generated `src/catalog/data.json` index. The facade's catalog tables own labels
and metadata.
`src/i18n/resources.rs` and `src/i18n/labels.rs` index generated label resources.

Catalog filters are validated against the generated selection index: `country`
for subdivisions, and `category` for units and unit preferences. Filters intersect
explicit `codes` and reject empty selections.

Catalogs and macro-generated enums derive Strum's `VariantArray`, `EnumIter`,
`EnumCount`, `FromRepr`, and `IntoStaticStr`. The facade re-exports Strum and
the enumeration traits; use `VARIANTS`, `iter()`, and `COUNT`. Canonical codes
use `const_into_str`; `from_repr()` follows zero-based declaration ordinals.
Macro derives resolve their Strum path through the caller's facade dependency
name. Maintained catalogs derive `EnumString` with explicit canonical codes,
unique aliases, and `ParseIsoCodeError`. The `3166-2` feature enables Strum PHF
parsing after benchmarking it against binary search.

## Data and labels

Pinned ISO snapshots and their checksums live in `data/iso`. CLDR/SIX selection
metadata, checksums, retrieval dates, and the snapshot's `as_of` date live in
`data/current`. `data/icu/english.json` records names extracted from the locked
ICU4X providers, including currency formatting precision and cash rounding.
`data/localization/coverage.json` records per-catalog source and fallback counts
for the supported display locales.
The targets match Koruma's locale inventory. Use `sr-RS` for its Cyrillic
Serbian target. The catalog runtime also accepts Koruma's `sr-SP` tag.
Complete upstream inputs stay at repository scope; published
crates contain their generated tables and selection index.

ICU4X owns English names for languages, countries, scripts, currencies, months,
and weekdays. Exclude codes whose ICU English name is absent; do not substitute
ISO labels or codes. Current subdivision and sex-code names come from pinned
ISO data and are generated as English FTL. `Display` uses the English label.
`tools/codegen/localization.py` generates sparse localized labels from ICU4X,
pinned CLDR and iso-codes catalogs, and registry tables. It also reads the
package's existing French translations. The es-fluent runtime uses the
selected locale's labels and falls back to canonical English for missing names.
The runtime formats built-in `#[iso_locale]` labels using ICU4X in the manager's
selected language, with English fallback. `#[iso_locale(custom)]` registers
application-owned Fluent keys.
Measurement-unit display names come directly from pinned CLDR English data.
`units.py` selects common regular CLDR core identifiers and requires every name.
The `units` feature supplies the catalog; `unit-conversion` delegates conversion
factors, temperature offsets, and reciprocal rules to ICU4X. Unit categories use
CLDR's grouping; ICU determines conversion compatibility.

`tools/codegen/policy.py` owns the current/common selection rules. Living
languages require CLDR modern locale coverage and a recommended default script.
Scripts require CLDR regular validity and recommended identifier usage.
Countries and subdivisions require current regular codes; currencies require
active tender circulation and presence in SIX's current ISO 4217 list. Locale
APIs and macros check components before and after ICU normalization and reject
variants and excluded representations. The Fluent identifier type can represent
language subtags that ICU4X rejects. Return the parser error at that boundary.

`relations.py` validates country ownership, closed parent references, and acyclic
subdivision hierarchies before rendering. Country/subdivision navigation and
country/currency slices are const; relationships preserve canonical code order.
Currency associations are active tender at the dated snapshot and permit several
currencies per country. `SubdivisionKind` preserves ISO source category names.

Regional defaults and language associations come from pinned CLDR supplemental
data. Keep functional population estimates and source status definitions intact.
Unit preferences preserve ranked choices, mixed components, thresholds, and
skeletons; compound components use ICU's parser. UN M49 geography uses the
published overview's hierarchy. IANA country associations combine the two pinned
zone tables; Jiff's bundled database supplies transitions and DST behavior.
ICU4X owns time-zone mappings and localized location formatting.

Telephone relationships preserve shared prefixes and global service codes.
Use the optional `phonenumber` adapter for parsing and validation. Postal metadata
combines the dated live source with pinned libaddressinput constants, resolves
the provider's documented ZZ schema defaults, and preserves language overrides.
Keep upstream templates, fields, and Java-compatible postal patterns intact.

## Regeneration and validation

Edit authoritative inputs or generator code first, then run `just generate`.
The generator extracts ICU names, validates catalogs, and formats every output
before replacing changed files. `just generate-check` checks all generated
outputs without modifying them and reports every differing path. Root `NOTICE`
and `LICENSE-*` files are the source for the copies shipped in each public crate.
The workspace license covers original code; public crate manifests preserve the
combined code/data SPDX expression. `NOTICE` maps those licenses to their sources.
Keep registry license statements and general website terms distinct in provenance.

Use `python3 -m tools.codegen --import-data /path/to/iso-codes` to snapshot a new
ISO checkout, compile its translations with GNU `msgfmt`, and regenerate.
The CLDR, IANA tz, and libphonenumber inputs use the same releases as the locked
ICU4X data packages, Jiff database, and phonenumber crate.
`python3 -m tools.codegen --check-releases` verifies the pins locally and in CI.
After updating those dependencies, run `python3 -m tools.refresh_release all`
or select `cldr`, `tz`, or `libphonenumber`, then regenerate. Refresh SIX
metadata and its provenance when updating the dated selection policy.
Review source and fallback counts in the generated coverage report.

Use the narrowest relevant validation while editing:

- `just codegen-test` for selection, ranges, literals, and output plans.
- `cargo test -p iso-types-macros --all-features --locked` for macro models
  and diagnostics.
- `cargo test -p iso-types-locale-consumer --locked` for real macro/runtime integration.
- `just test` for default, minimal, and full Fluent configurations.
- `just test-features` for isolated optional regional features; use
  `python3 tools/check_features.py --wasm` to include facade and consumer WASM checks.
- `just verify` before committing cross-cutting changes. It includes generation,
  formatting, feature tests, Clippy, and rustdoc.
- `just package` to verify the public crate archives without uploading.

After CI passes on `master`, Release-plz publishes unpublished versions of
`iso-types-macros`, `iso-types`, and `iso-types-locations`. Their crates.io
trusted publishers use the `ci.yml` workflow and the `release` environment.

## Browser examples

The featureless `web` package demonstrates every catalog/data area with Dioxus,
es-fluent, and es-fluent-manager-dioxus. Keep messages reachable from its library
target and maintain both `en-US` and `fr-FR` resources. Render catalog names
with the facade’s Fluent labels. `#[iso_locale]` owns the locale choices.

`just web-i18n` validates registration and translations. Use
`cargo test -p web --lib --locked` for the example behavior and route manifest,
and `cargo check -p web --target wasm32-unknown-unknown --locked` for the browser
target. `just web-build` builds every promised static destination; `just web`
starts live development and `just web-preview` serves the assembled artifact
under `/iso-types/`. Keep `Cargo.lock` committed before the locked Dioxus build.

Example pictograms are owned by `web/src/visuals/` and local SVG assets under
`web/public/assets/icons/`. Keep `Icon` variants and kebab-case SVG stems aligned.
Use typed unit categories and usages for quantity/context mappings; keep labels
as the accessible names and retain the country/region meaning of flags.

Pin all shared crates and the reusable Pages workflow to the same full revision.
Shared owns the shell, components, styles, preview, and assembly. Consumer CSS
contains the catalog workbench's controls and result layouts. Validate source and
the assembled artifact with the shared skill's consumer audit when changing the
site contract, and inspect direct navigation and locale changes in the browser.

Additional registry inputs, checksums, source terms, releases, and retrieval dates
live in `data/registries`. Preserve complete upstream inputs and every UN/LOCODE
alternative listing. `tools/import_packaging.py` refreshes the full XLS snapshot
with pinned xlrd 2.0.2; normal generation uses the Python standard library.
MIC support reads application-supplied CSV; keep registry contents outside the
repository. Root `LICENSE-CC-BY-4.0` covers attributed UNECE derived selections.
