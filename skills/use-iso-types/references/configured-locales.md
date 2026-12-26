# Configured locales and Fluent labels

Check the resolved `iso-types` version and features for the consuming package. These examples use the es-fluent 0.23 integration and the generated catalog labels from the same repository revision as this skill.

## Build the enum in the package that owns the locale configuration

1. Enable `locales` for `#[iso_locale]` and `fluent` for typed labels. Import `iso_locale` through the facade, including through a dependency alias. Use compatible releases of es-fluent, its manager, and `es-fluent-build`.
2. Set `fallback_language` and `assets_dir` in the owning package's `i18n.toml`. With `fallback_language = "en-US"` and `assets_dir = "i18n"`, a package named `my-app` using the embedded manager's default domain reads `i18n/en-US/my-app.ftl` and `i18n/fr-FR/my-app.ftl`. Use ICU-canonical locale tags within the package's current catalog scope, with complete ICU English names. The fallback becomes the enum's `Default`.
3. Add `es-fluent-build` to that package's build dependencies and call `es_fluent_build::track_i18n_assets()` from `build.rs`. This tracks locale directories and fallback configuration for macro expansion.
4. Register the package's resources through its es-fluent manager. Keep registration and the generated enums reachable from the library target when the package provides one.

## Switch the language through the manager

This embedded-manager example uses a package with `en-US` and `fr-FR` resources. It enables `3166-1` for `Iso3166_1`. In a Dioxus application, use its existing es-fluent context to select the locale and to render the same typed values.

```rust
use es_fluent_manager_embedded::EmbeddedI18n;
use iso_types::{Iso3166_1, iso_locale};

es_fluent_manager_embedded::define_i18n_module!();

#[iso_locale]
enum Language {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let i18n = EmbeddedI18n::try_new_with_language(Language::default())?;
    let country = Iso3166_1::Us;
    assert_eq!(i18n.localize_message(&country), "United States");
    assert_eq!(i18n.localize_message(&Language::FrFr), "French (France)");

    i18n.select_language("fr-FR".parse::<Language>()?)?;
    assert_eq!(i18n.localize_message(&country), "États-Unis");
    assert_eq!(i18n.localize_message(&Language::FrFr), "français (France)");
    assert_eq!(country.code(), "US");
    Ok(())
}
```

Pass a picker value directly to manager selection. For APIs that need an identifier, convert it to `iso_types::LanguageIdentifier` for es-fluent or `iso_types::icu_locale::LanguageIdentifier` for ICU4X. Current forms such as `eng-US` normalize before matching the configured set. Distinguish `LocaleConversionError::Invalid` for malformed input, `OutOfScope` for excluded or deprecated components or variants, and `Unsupported` for in-scope locales outside the picker.

## Choose who supplies the label

| Picker requirement | Setup |
| --- | --- |
| Show the stable English name | Call `english_name()` or use `Display`. Maintained catalog `Display` is behind `fmt`. |
| Localize a catalog value or subset | Enable `fluent` and call the active manager's `localize_message`. Catalog labels come from bundled upstream data with English fallback. |
| Localize a built-in `#[iso_locale]` picker label | Enable `locales` and `fluent` and call the active manager's `localize_message`. ICU4X supplies the name in the selected language, such as `法文（法國）` for `fr-FR` in a `zh-Hant-TW` UI. Names that ICU4X cannot supply fall back to English. |
| Let translators choose the names | Enable `locales` and `fluent`, declare `#[iso_locale(custom)]`, and supply exact locale-tag keys such as `fr-FR` in the declaring package's FTL domain. Render through that package's registered manager module. |

The macro supplies `FluentMessage` when enabled. Add resources for the application's own UI messages and let iso-types supply catalog labels. Check the [catalog locale targets](https://github.com/stayhydated/iso-types/blob/master/data/localization/targets.json) and [coverage report](https://github.com/stayhydated/iso-types/blob/master/data/localization/coverage.json) for the source revision in use. Test localization by switching the language on the same manager and checking a translated value, a fallback value, and the original canonical code. If an optimized application drops the iso-types runtime registration, call `iso_types::i18n::force_link()` before initializing the manager.
