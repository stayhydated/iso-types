# Localize catalog and picker labels

Enable the `fluent` feature and render an ISO catalog value with your es-fluent
0.23 manager's `localize_message(&value)`. For example, `Iso3166_1::Us` displays
as **États-Unis** in `fr-FR`. Store its code, `US`, as the value selected by the
user.

The library supplies catalog labels for 30 locales using pinned ICU4X, CLDR,
iso-codes, and registry data. Coverage differs by catalog. Missing labels fall
back to canonical English. [Catalog targets][targets] · [Coverage by locale and catalog][coverage]

## Configure a language picker

1. Enable `locales` and `fluent` on `iso-types`. Use es-fluent 0.23 with your
   application's manager and add `es-fluent-build` 0.23 as a build dependency.
2. Configure the picker package in `i18n.toml`. With the embedded manager's
   default domain, name each Fluent file after the Cargo package. For example,
   a package named `my-app` uses `i18n/en-US/my-app.ftl` and
   `i18n/fr-FR/my-app.ftl`. A mismatched filename can cause
   `LanguageNotSupported` even when the locale directory exists.

   ```toml
   assets_dir = "i18n"
   fallback_language = "en-US"
   ```

3. In that package's `build.rs`, track localization inputs so changing a locale
   directory also rebuilds the picker.

   ```rust,ignore
   fn main() {
       es_fluent_build::track_i18n_assets();
   }
   ```

4. Declare the picker in the same package and register the application's
   message module with its manager.

   ```rust,ignore
   #[iso_types::iso_locale]
   enum Language {}
   ```

The macro fills the enum from the locale directories and makes the fallback
locale its `Default`. Import `iso_types::VariantArray` to populate the picker
from `Language::VARIANTS`. Pass the selected variant to the manager's language
selection API, then render both the picker and catalog values through that
manager. A working embedded-manager consumer exercises these steps.
[Consumer example][consumer]

## Choose how labels appear

Built-in picker labels use ICU4X to name each locale in the current interface
language. A Traditional Chinese interface can display `fr-FR` as **法文（法國）**.
If ICU4X cannot supply the localized name, the picker displays the English name.

Use canonical ICU locale tags for the picker directories. For Cyrillic Serbian
in Serbia, use `sr-RS`. Catalog lookups also accept Koruma's `sr-SP` tag.

Use `#[iso_locale(custom)]` when your application owns the picker wording.
Supply the exact locale tags, such as `fr-FR`, as messages in the application's
Fluent resources.

## Handle locale input

`parse_language_identifier()` normalizes supported ISO aliases. For example,
`eng-US` becomes `en-US`. A configured picker can reject a valid locale if the
application does not offer it.

```rust
# extern crate iso_types;
use iso_types::{langid, parse_language_identifier};

let locale = parse_language_identifier("eng-US")?;
assert_eq!(locale, langid!("en-US"));
# Ok::<(), iso_types::LocaleConversionError>(())
```

When the input is already an es-fluent `LanguageIdentifier`, use
`canonicalize_language_identifier()` to normalize it or `locale_english_name()`
to get an English display name. Fluent can represent some identifiers ICU4X
rejects. Those names return `LocaleNameError::UnsupportedIdentifier` with the
ICU4X parse error. Use a fallback arm when matching `LocaleNameError` to
handle future error variants.

[targets]: https://github.com/stayhydated/iso-types/blob/master/data/localization/targets.json
[coverage]: https://github.com/stayhydated/iso-types/blob/master/data/localization/coverage.json
[consumer]: https://github.com/stayhydated/iso-types/tree/master/tests/locale-consumer
