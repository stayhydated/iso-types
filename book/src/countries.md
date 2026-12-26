# Country and address choices

Use the same `Iso3166_1` value to populate subdivision choices, plan an address
form, and look up currencies or time zones.

## Populate a subdivision picker

Enable `3166-2` and call `country.subdivisions()` to list a country's
subdivisions. Canada's entries include provinces and territories. The United
States' entries include states and DC. Call `kind()` for the source category.

```rust
# extern crate iso_types;
use iso_types::{Iso3166_1, Iso3166_2};

assert_eq!(Iso3166_1::Ca.subdivision("QC"), Some(Iso3166_2::CaQc));
assert_eq!(Iso3166_2::CaQc.country(), Iso3166_1::Ca);
```

The geography example keeps the country and optional subdivision together. On a
country change it retains an existing valid choice or selects the new country's
first root subdivision. Countries with no subdivisions show an empty state.
Selecting a subdivision also shows its parent and children where ISO supplies
those relationships. Root subdivisions follow ISO's hierarchy.

## Build an address form

Enable `addresses` and call `country.address_metadata()` to get the country's
schema when one is available. Use `fields` for the source order and
`is_required()` for required fields. Call
`field_label(AddressField::AdministrativeArea)` for a typed label such as
`State` or `Province`. Ireland uses Eircode, India uses PIN, and Hong Kong omits
the postal-code field.

The address preview rebuilds its fields when the country changes. It exposes
the original template and postal examples alongside the form. Source templates
and Java-compatible postal expressions need an appropriate formatter or
validation engine before being used for address submission.

## Offer currency and time-zone choices

With `4217`, use `country.currencies()` for active tender. With `time-zones`,
use `country.time_zones()` for IANA zone choices. Present each returned value
so users can select the currency or zone that fits their situation.
The currency page shows current tender and lets you inspect precision and
cash-rounding metadata. The time-zone page selects a country-associated IANA
zone and uses Jiff to convert an explicit instant, including daylight saving.
The `time-zones` feature re-exports Jiff 1 as `iso_types::jiff`.
`TimeZoneId::at` accepts its `Timestamp` and returns a `Result` containing a
`ZonedDateTime`. Use the re-export to keep these types aligned.

## Split an international telephone prefix

With the `calling-codes` feature, use `CallingCode::split_prefix` on a number
beginning with `+`. The remainder preserves leading zeroes and extensions.
Use `countries()` on the result when a country picker needs geographic entries.
Shared codes can have multiple countries, and global services have an empty
country list.

```rust
use iso_types::CallingCode;

let (code, number) = CallingCode::split_prefix("+35809123x42").unwrap();
assert_eq!(code, CallingCode::C358);
assert_eq!(number, "09123x42");
```
