# Use ISO catalog values

Use `iso-types` to parse external codes, keep a canonical code for storage, and
look up related data through typed values. The default features include
countries, currencies, and the subset macro. The crate requires Rust 1.100 or
newer.

## Parse and store a code

ISO catalog parsing is case-sensitive. Each catalog accepts its canonical
spelling and any supported, unambiguous alternate representation. For example,
the country catalog accepts an alpha-3 alias and returns the alpha-2 identity.

```rust
# extern crate iso_types;
use iso_types::Iso3166_1;

let country: Iso3166_1 = "CAN".parse()?;
assert_eq!(country.code(), "CA");
assert_eq!(country.english_name(), "Canada");
# Ok::<(), iso_types::ParseIsoCodeError>(())
```

Store `code()` to retain the canonical spelling and leading zeros. Use
`english_name()` for an English label or `Display` with the `fmt` feature.
For translated display text, see [Localize catalog and picker labels](localization.md).

The catalogs select current, commonly used codes from pinned data. An invalid
code or an entry outside that selection returns `ParseIsoCodeError`. If the set
of values in your application is smaller than the maintained catalog, declare a
subset.

## Declare the subset your application accepts

Enable `macros` and the feature for the catalog you want. Give `#[iso_enum]` an
empty enum and list the canonical codes. This example accepts US dollars and
Japanese yen. The subset accepts the same aliases as the maintained catalog
for those currencies.

```rust
# extern crate iso_types;
use iso_types::{Iso4217, VariantArray as _, iso_enum};

#[iso_enum(standard = "4217", codes = ["USD", "JPY"])]
enum PaymentCurrency {}

let currency: PaymentCurrency = "392".parse()?;
assert_eq!(currency.code(), "JPY");
assert_eq!(currency.catalog_value(), Iso4217::Jpy);
assert_eq!(currency.catalog_value().fraction_digits(), 0);
assert_eq!(PaymentCurrency::VARIANTS, &[PaymentCurrency::Usd, PaymentCurrency::Jpy]);
assert!("EUR".parse::<PaymentCurrency>().is_err());
# Ok::<(), iso_types::ParseIsoCodeError>(())
```

Omit `codes` to select the full catalog or all entries matching a filter. Use
`country = "US"` with `3166-2` for US subdivisions or `category = "length"`
with `units` for length units. The `unit-preferences` catalog also accepts
`category`. When you supply both a filter and explicit codes, the macro selects
their intersection and reports an error if it is empty.

Import `VariantArray`, `IntoEnumIterator`, and `EnumCount` for `VARIANTS`,
`iter()`, and `COUNT`. Explicit subsets preserve declaration order.
`from_repr()` uses the zero-based ordinal in that order. Use parsing to accept
ISO numeric codes.

## Use measurement metadata and conversions

Enable `units` to parse common CLDR core identifiers such as `meter`. Add
`unit-conversion` to convert values using ICU4X.

```rust
# extern crate iso_types;
use iso_types::MeasurementUnit;

let meters: MeasurementUnit = "meter".parse()?;
let centimeters = meters.convert(1.0, MeasurementUnit::Centimeter)?;
assert_eq!(centimeters, 100.0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Reuse a converter created with `converter_to::<f64>()` when converting many
values between the same units. Incompatible dimensions return
`UnitConversionError`. Use a locale-aware formatter for unit symbols and
plural forms.
