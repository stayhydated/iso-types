# iso-types-macros

[![iso-types-macros on crates.io][crate-badge]][crate]

The procedural macros behind iso-types fill empty enums with catalog values or
configured locale tags. Applications use the facade's `macros` feature for
`#[iso_enum]` and its `locales` feature for `#[iso_locale]`. The implementation
crate serves macro and expansion tooling. [iso-types][facade]

Requires Rust 1.100 or newer.

## Features

The default configuration has no optional features.

| Feature | Default | Purpose |
| --- | --- | --- |
| `fluent` | No | Generate Fluent message implementations through the iso-types facade. |
| `locales` | No | Generate locale enums from the invoking package's es-fluent configuration. |

The macro API documents accepted attributes and declaration shape.
[Macro reference][api]

[crate-badge]: https://img.shields.io/crates/v/iso-types-macros.svg?label=iso-types-macros
[crate]: https://crates.io/crates/iso-types-macros
[facade]: https://crates.io/crates/iso-types
[api]: https://docs.rs/iso-types-macros
