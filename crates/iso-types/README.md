# iso-types

[![iso-types on crates.io][crate-badge]][crate]

Use `iso-types` for typed ISO codes, regional data, and application-specific
catalog subsets. Each catalog exposes canonical codes, English names, parsing,
and domain metadata. The facade also provides locale pickers and catalog
localization through es-fluent.

Requires Rust 1.100 or newer. The Fluent integration targets es-fluent 0.22.
The optional ICU conversion APIs use the pinned ICU4X 2.4 release.

## Features

| Feature | Default | Purpose |
| --- | --- | --- |
| `fmt` | Yes | English `Display` for every catalog enum. |
| `macros` | Yes | Re-export `iso_enum`. |
| `icu` | Yes | ICU locale/calendar re-exports and typed ISO conversions. |
| `locales` | No | ICU locale parsing and naming. Re-exports `iso_locale` and Fluent-facing `LanguageIdentifier`/`langid`. |
| `fluent` | No | `FluentMessage` and catalog-backed labels for 30 locales with English fallback. |
| `full` | No | Enable all catalogs and regional relationships, including Jiff zone rules and local MIC imports. Enable optional integration adapters separately. |
| `639-1` | Yes | `Iso6391`: current languages with two-letter identifiers. |
| `639-2` | No | `Iso6392`: current languages with three-letter identifiers. |
| `639-3` | No | `Iso6393`: current living languages, scope, and kind. |
| `3166-1` | Yes | `Iso3166_1`: countries with alpha-3 and numeric representations. |
| `3166-2` | No | `Iso3166_2` and `SubdivisionKind`: typed hierarchy and country navigation. Enables `3166-1`. |
| `4217` | Yes | `Iso4217`: active tender currencies, numeric representations, and ICU formatting precision. |
| `15924` | Yes | `Iso15924`: recommended modern scripts and numeric representations. |
| `5218` | Yes | `Iso5218`: human sex interchange codes. |
| `8601` | Yes | `Iso8601Weekday` and `Iso8601Month`: numbered weekdays and months. |
| `units` | No | `MeasurementUnit` and `UnitCategory`: 148 common CLDR measurement identifiers and English names. |
| `unit-conversion` | No | Enable `units` and ICU4X unit conversion, including temperature offsets and reciprocal fuel economy. |
| `regions` | No | `GeographicRegion`: 30 UN M49 regions, hierarchy, and country associations. Enables `3166-1`. |
| `regional-preferences` | No | Week, calendar, hour-cycle, measurement-system, and paper-size defaults. Enables `3166-1`, `8601`, and `icu`. |
| `unit-preferences` | No | `UnitUsage`: 35 CLDR usage categories with ranked and mixed-unit choices. Enables `units` and `3166-1`. |
| `language-relations` | No | Language/country/script associations, population metadata, macrolanguage membership, and ICU directionality. Enables `639-1`, `3166-1`, `15924`, and `icu`. |
| `time-zones` | No | `TimeZoneId`: 419 IANA time zones including UTC, country associations, and Jiff's bundled rules. Enables `3166-1`. |
| `time-zone-localization` | No | ICU time-zone conversions and localized location names. Enables `time-zones` and `icu`. |
| `calling-codes` | No | `CallingCode`: 215 telephone prefixes, country associations, and global service prefixes. `CallingCode::split_prefix` returns the code and borrowed remainder of an international number. Enables `3166-1`. |
| `phone-numbers` | No | Re-export `phonenumber` and convert country identifiers for parsing and validation. Enables `calling-codes`. |
| `addresses` | No | Address templates, required fields, postal data, typed Fluent labels, and language overrides. Enables `3166-1`. |
| `numbering-systems` | No | `NumberingSystem` and inherited CLDR locale numbering preferences. Enables `locales`. |
| `216` | No | `Iso216`: ISO A0–A10 and B0–B10 paper dimensions in millimeters. |
| `639-5` | No | `Iso6395`: 115 language groups and their published coding hierarchy. |
| `13616` | No | Registered `IbanFormat` metadata and validated `Iban`. Enables `3166-1`. |
| `10383` | No | `Iso10383` identifiers and a date-selected `MarketRegistry` imported from local CSV. Enables `3166-1`. |
| `trade-units` | No | `TradeUnit`: 2,161 UNECE Rec 20 codes, including Rec 21 package counts. |
| `packaging` | No | `PackagingType`: 405 current UNECE Rec 21 package codes. |

Catalogs cover a dated selection of current, commonly used codes. Save
`code()` for persistence and use `english_name()` for a locale-independent
English label.
When rendering through an es-fluent manager, `fluent` uses the selected locale
and falls back to English for missing names. [Catalog locale coverage][coverage]

Choose the locations crate for the UN/LOCODE transport directory.
[iso-types-locations][locations]

## Example

With the default features, declare the countries your application accepts.
The subset recognizes the catalog's alternate codes and returns the maintained
country through `catalog_value()`.

```rust
# #[cfg(all(feature = "macros", feature = "3166-1"))] {
use iso_types::{Iso3166_1, VariantArray as _, iso_enum};

#[iso_enum(standard = "3166-1", codes = ["CA", "US"])]
enum Market {}

let market: Market = "USA".parse()?;
assert_eq!(market.code(), "US");
assert_eq!(market.catalog_value(), Iso3166_1::Us);
assert_eq!(Market::VARIANTS, &[Market::Ca, Market::Us]);
# }
# Ok::<(), iso_types::ParseIsoCodeError>(())
```

[crate-badge]: https://img.shields.io/crates/v/iso-types.svg?label=iso-types
[crate]: https://crates.io/crates/iso-types
[coverage]: https://github.com/stayhydated/iso-types/blob/master/data/localization/coverage.json
[locations]: https://crates.io/crates/iso-types-locations
