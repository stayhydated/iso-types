# Select data for an application

Check the features on the consuming package's `iso-types` dependency. With defaults disabled, enable each catalog used directly and `fmt` when the maintained catalog needs English `Display`. The `full` feature groups catalogs and relationships. Enable adapters such as `unit-conversion`, `time-zone-localization`, or `phone-numbers` for the operations that use them.

| Application need | Feature and lookup | What to preserve |
| --- | --- | --- |
| Subdivision selector | `3166-2` adds `country.subdivisions()`, `root_subdivisions()`, and `subdivision("CA")` for a country-relative suffix. | Store the full code (e.g. `US-CA`). Use `kind()`, `parent()`, and `children()` for the hierarchy. |
| Active tender in a country | `3166-1` + `4217` expose `country.currencies()` and `currency.countries()`. | These slices reflect the snapshot date. A country can have zero, one, or several entries. Use currency precision and cash-rounding metadata for formatting. |
| Region, language, or formatting defaults | `regions` exposes the UN M49 chain. Use `language-relations` for country/language/script associations and `regional-preferences` for week defaults and ranked `preferred_calendars`. | A country's languages and regional defaults are suggestions for the UI. Keep explicit user choices. With `numbering-systems`, call `numbering_preferences("ar-MA")` for the `default`, `native`, `traditional`, and `finance` preferences. |
| Measurements | `units` supplies `MeasurementUnit`. Use `unit-preferences` for `country.unit_preferences(usage)` and `unit-conversion` for `source.convert(value, target)`. | Keep preference rank, thresholds, ordered mixed-unit components and formatting skeletons. ICU determines conversion compatibility, including offsets and reciprocal conversions. |
| Time zones | `time-zones` supplies `TimeZoneId` and Jiff rules. Use `zone.at(instant)` for an offset at a specific instant. | Store the canonical IANA `code()` after parsing an alias. Use the es-fluent manager for bundled labels or enable `time-zone-localization` to call ICU's `localized_name(&locale)` with an explicit display locale. |
| Telephone and postal inputs | `calling-codes` links countries and prefixes. Use `phone-numbers` for parsing and validation. Use `addresses` for `country.address_metadata()`. | Prefixes can be shared or identify global services. Handle optional address metadata and use its templates, field requirements, and language overrides. |

## Registry records

- Use `13616` and parse an `Iban` for registered format and checksum validation. A validated string establishes format and checksum only.
- Use `10383` to parse an `Iso10383` identifier. To check registry membership or retrieve the market name, load the application's MIC CSV with `MarketRegistry::from_csv(reader, date)` and query the registry for that date.
- Depend directly on `iso-types-locations` for UN/LOCODE. Parse an `UnLocode` and iterate `records()` when displaying source listings. One code can have multiple names, functions, or coordinates. Enable that crate's `subdivisions` feature for typed subdivision lookup.
- Use `trade-units` for UNECE trade codes and `packaging` for packaging codes. Where a trade unit maps to a `MeasurementUnit`, enable `units` for the typed link. Use `216` for ISO paper dimensions and `639-5` for the language-group hierarchy.
