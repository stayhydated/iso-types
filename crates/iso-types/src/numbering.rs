//! Numbering systems and resolved CLDR locale defaults.

mod data;
pub use data::NumberingSystemKind;

use crate::{LocaleConversionError, NumberingSystem};
use icu_locale::{LanguageIdentifier, fallback::LocaleFallbacker};

/// CLDR defaults after locale inheritance and numbering-category fallback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NumberingPreferences {
    pub default: NumberingSystem,
    pub native: NumberingSystem,
    pub traditional: NumberingSystem,
    pub finance: NumberingSystem,
}

/// Resolve a current/common language identifier to its CLDR numbering preferences.
///
/// An exact locale has priority. Other locales follow ICU4X inheritance, including
/// scripts implied by a region.
///
/// Explicit application and Unicode `nu` preferences take precedence over these defaults.
///
/// # Errors
///
/// Returns an error when the locale is invalid, outside the catalog scope, or has no
/// numbering preferences in its fallback chain.
pub fn numbering_preferences(input: &str) -> Result<NumberingPreferences, LocaleConversionError> {
    let canonical = crate::parse_language_identifier(input)?;
    let tag = canonical.to_string();
    let find = |key: &str| {
        data::PREFERENCES
            .binary_search_by_key(&key, |(locale, _)| *locale)
            .ok()
            .map(|index| data::PREFERENCES[index].1)
    };
    if let Some(preferences) = find(&tag) {
        return Ok(preferences);
    }
    let id: LanguageIdentifier = tag
        .parse()
        .expect("validated language identifier has ICU syntax");
    let fallbacker = LocaleFallbacker::new();
    let mut chain = fallbacker
        .for_config(Default::default())
        .fallback_for((&id).into());
    while !chain.get().is_unknown() {
        if let Some(preferences) = find(&chain.get().to_string()) {
            return Ok(preferences);
        }
        chain.step();
    }
    Err(LocaleConversionError::Unsupported(canonical))
}
