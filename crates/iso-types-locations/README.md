# iso-types-locations

[![iso-types-locations on crates.io][crate-badge]][crate]

Use `iso-types-locations` for the bundled UN/LOCODE transport directory. Look up
locations by code or by country, inspect transport functions and coordinates,
and read every published alternative listing. Country values use the same
`Iso3166_1` type as the facade. [iso-types][facade]

Requires Rust 1.100 or newer.

## Features

The default configuration has no optional features. Enable `subdivisions` to
resolve published subdivision suffixes to the current ISO catalog.

| Feature | Default | Purpose |
| --- | --- | --- |
| `subdivisions` | No | Return `Iso3166_2` values for current mappings. |

## Example

Parse Helsinki's UN/LOCODE and read its source listings. The lookup preserves
alternative names and metadata for the same code.

```rust
use iso_types_locations::UnLocode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let helsinki: UnLocode = "FIHEL".parse()?;
    assert_eq!(helsinki.country().code(), "FI");
    for listing in helsinki.records() {
        println!("{helsinki}: {} ({})", listing.name, listing.function_code);
    }
    Ok(())
}
```

`UnLocode::RELEASE` identifies the bundled snapshot. Store `code()` when
persisting a location, and use `records()` to inspect its alternative names
and metadata. [API reference][api]

[crate-badge]: https://img.shields.io/crates/v/iso-types-locations.svg?label=iso-types-locations
[crate]: https://crates.io/crates/iso-types-locations
[facade]: https://crates.io/crates/iso-types
[api]: https://docs.rs/iso-types-locations
