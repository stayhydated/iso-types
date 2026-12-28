//! Numbering systems and resolved CLDR locale defaults.

mod data;
pub use data::NumberingSystemKind;

use crate::{LocaleConversionError, NumberingSystem};
use icu_locale::{DataLocale, fallback::LocaleFallbacker};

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
/// scripts implied by a region. CLDR's root preferences apply at the end of the chain.
///
/// Explicit application and Unicode `nu` preferences take precedence over these defaults.
///
/// # Errors
///
/// Returns an error when the locale is invalid or outside the catalog scope.
pub fn numbering_preferences(input: &str) -> Result<NumberingPreferences, LocaleConversionError> {
    let id = DataLocale::from(crate::locale::parse_icu_identifier(input)?);
    let find = |key: &DataLocale| {
        data::PREFERENCES
            .binary_search_by(|(locale, _)| key.strict_cmp(locale.as_bytes()).reverse())
            .ok()
            .map(|index| data::PREFERENCES[index].1)
    };
    if let Some(preferences) = find(&id) {
        return Ok(preferences);
    }
    let fallbacker = LocaleFallbacker::new();
    let mut chain = fallbacker.for_config(Default::default()).fallback_for(id);
    while !chain.get().is_unknown() {
        if let Some(preferences) = find(chain.get()) {
            return Ok(preferences);
        }
        chain.step();
    }
    Ok(data::ROOT_PREFERENCES)
}
