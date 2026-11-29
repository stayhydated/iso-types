# iso-types

[![CI][ci-image]][ci]
[![Book][book-image]][book]
[![iso-types on crates.io][crate-badge]][crate]

iso-types gives Rust applications typed ISO codes, regional relationships, and
measurement units. Define the subset your application accepts, use canonical
codes for storage, and render catalog labels in the user's language with
es-fluent.

The public crates require Rust 1.100 or newer.

## Overview

- Parse current ISO codes and supported aliases. Access related data such as
  subdivisions, active tender currencies, and address schemas through typed
  country values.
- Use `#[iso_enum]` for application subsets and `#[iso_locale]` for language
  pickers. The `fluent` feature supplies catalog labels for 30 locales with
  English fallback.
- Explore the data and switch the gallery between English and French.
  [Interactive examples][examples]

## Crates

| Crate | Purpose |
| --- | --- |
| [`iso-types`][types] | Start here for catalogs, regional lookups, subsets, and localization. |
| [`iso-types-locations`][locations] | Query the UN/LOCODE transport directory and inspect its alternative listings. |
| [`iso-types-macros`][macros] | Procedural macros provided to applications through the facade. |

## Example

With the default features, parse a country alias and read the canonical code.

```rust
use iso_types::{Iso3166_1, ParseIsoCodeError};

fn main() -> Result<(), ParseIsoCodeError> {
    let country: Iso3166_1 = "CAN".parse()?;
    assert_eq!(country.code(), "CA");
    assert_eq!(country.english_name(), "Canada");
    Ok(())
}
```

For guidance on feature selection, typed catalogs, and locale switching, see
the project skill. [use-iso-types][skill]

[ci-image]: https://github.com/stayhydated/iso-types/actions/workflows/ci.yml/badge.svg?branch=master
[ci]: https://github.com/stayhydated/iso-types/actions/workflows/ci.yml
[book-image]: https://img.shields.io/badge/book-guide-blue
[book]: https://stayhydated.github.io/iso-types/book/
[crate-badge]: https://img.shields.io/crates/v/iso-types.svg?label=iso-types
[crate]: https://crates.io/crates/iso-types
[types]: crates/iso-types/README.md
[locations]: crates/iso-types-locations/README.md
[macros]: crates/iso-types-macros/README.md
[examples]: https://stayhydated.github.io/iso-types/examples/
[skill]: skills/use-iso-types/SKILL.md
