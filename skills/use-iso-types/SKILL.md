---
name: use-iso-types
description: >-
  Integrate or troubleshoot iso-types in Rust applications. Use for typed ISO codes and regional
  lookups, application subsets with #[iso_enum], es-fluent catalog labels and language pickers
  with #[iso_locale], and UN/LOCODE lookup with iso-types-locations.
---

# Use iso-types

## Choose the type

- Use a maintained enum such as `Iso3166_1` or `Iso4217` when the field accepts any country or currency in the catalog. These catalogs reflect a dated selection of current, common entries. Preserve the parse error when input falls outside that selection.
- Use `#[iso_enum]` for an application rule such as “we accept these two currencies.” Import the macro from the `iso-types` facade. Enable `macros` and the matching catalog feature on the consuming dependency. Both are enabled by default for the currency example below.
- Use `#[iso_locale]` for a picker that must match the application's translations. Its variants come from the owning package's es-fluent configuration. For a picker or localized catalog labels, see [configured locales and Fluent labels](references/configured-locales.md).
- For subdivision, currency, unit, time-zone, contact, or registry metadata, follow the relationships exposed by the maintained types. See [regional data and feature selection](references/regional-data.md).

## Declare and use a subset

```rust
use iso_types::{iso_enum, Iso4217, ParseIsoCodeError, VariantArray as _};

#[iso_enum(standard = "4217", codes = ["USD", "JPY"])]
enum PaymentCurrency {}

fn main() -> Result<(), ParseIsoCodeError> {
    let currency: PaymentCurrency = "392".parse()?;
    assert_eq!(currency.code(), "JPY");
    assert_eq!(currency.catalog_value().fraction_digits(), 0);
    assert_eq!(PaymentCurrency::VARIANTS, &[PaymentCurrency::Usd, PaymentCurrency::Jpy]);
    assert!(PaymentCurrency::try_from(Iso4217::Eur).is_err());
    Ok(())
}
```

Give the macro an empty, non-generic enum and unique canonical strings in `codes`. At runtime, parsing accepts the catalog's case-sensitive canonical codes and unique aliases, then checks subset membership. Call `catalog_value()` for the full metadata. Use the shared `IsoCode` trait when handling several catalogs generically.

Omit `codes` to select the whole catalog or all entries matching a filter. Use `country = "US"` with `standard = "3166-2"`, or `category = "length"` with `"units"` or `"unit-preferences"`. A filter intersects explicit codes and an empty result fails at compile time.

Persist `code()`. Use `english_name()` or `Display` with `fmt` for the English label. Enable `fluent` and call the active manager's `localize_message(&value)` for localized catalog and subset labels. The bundled French labels serve `fr-FR` and `fr`, with English fallback. Calling prefixes and ISO 216 sizes display their canonical codes.

Import `VariantArray`, `IntoEnumIterator`, or `EnumCount` from the facade for `VARIANTS`, `iter()`, or `COUNT`. An explicit list preserves declaration order, so `from_repr()` interprets a zero-based position. Parse external numeric codes as strings to preserve leading zeros.
