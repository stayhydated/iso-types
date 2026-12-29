mod scope;

use crate::LanguageIdentifier;
use icu_locale::names::{LanguageIdentifierDisplayName, LanguageIdentifierDisplayNameOptions};
use icu_locale::{
    LanguageIdentifier as IcuLanguageIdentifier, Locale, LocaleCanonicalizer, locale,
};
use writeable::TryWriteable;

/// Parse current, common locale data and normalize current ISO representations with ICU4X.
///
/// # Errors
///
/// Returns an error when ICU4X rejects the syntax or the identifier falls outside the catalog scope.
pub fn parse_language_identifier(input: &str) -> Result<LanguageIdentifier, LocaleConversionError> {
    parse_icu_identifier(input).map(to_fluent_identifier)
}

pub(crate) fn parse_icu_identifier(
    input: &str,
) -> Result<IcuLanguageIdentifier, LocaleConversionError> {
    let id = input.parse::<IcuLanguageIdentifier>().map_err(|source| {
        LocaleConversionError::Invalid {
            input: input.to_owned(),
            source,
        }
    })?;
    current_identifier(id)
}

fn current_identifier(
    id: IcuLanguageIdentifier,
) -> Result<IcuLanguageIdentifier, LocaleConversionError> {
    if !scope::includes(&id) {
        return Err(LocaleConversionError::OutOfScope(to_fluent_identifier(id)));
    }
    let canonical = canonicalize(id);
    if !scope::includes(&canonical) {
        return Err(LocaleConversionError::OutOfScope(to_fluent_identifier(
            canonical,
        )));
    }
    Ok(canonical)
}

fn canonicalize(id: IcuLanguageIdentifier) -> IcuLanguageIdentifier {
    let mut locale: Locale = id.into();
    LocaleCanonicalizer::new_extended().canonicalize(&mut locale);
    locale.id
}

fn to_fluent_identifier(id: IcuLanguageIdentifier) -> LanguageIdentifier {
    id.to_string()
        .parse()
        .expect("ICU language identifiers are valid Fluent identifiers")
}

/// Normalize a Fluent identifier with ICU4X.
///
/// # Errors
///
/// Returns an error when ICU4X rejects the syntax or the identifier falls outside the catalog scope.
pub fn canonicalize_language_identifier(
    locale: &LanguageIdentifier,
) -> Result<LanguageIdentifier, LocaleConversionError> {
    parse_language_identifier(&locale.to_string())
}

/// Format an English locale name from ICU4X, requiring names for every component.
///
/// # Errors
///
/// Returns an error when the identifier is outside the catalog scope or ICU4X cannot supply a name.
pub fn icu_locale_english_name(locale: &IcuLanguageIdentifier) -> Result<String, LocaleNameError> {
    icu_locale_name(locale, &locale!("en"))
}

fn icu_locale_name(
    locale: &IcuLanguageIdentifier,
    display_locale: &Locale,
) -> Result<String, LocaleNameError> {
    let target = current_identifier(locale.clone())
        .map_err(|_| LocaleNameError::OutOfScope(locale.clone()))?;
    let name = LanguageIdentifierDisplayName::try_new_heavy(
        display_locale.into(),
        target.clone(),
        LanguageIdentifierDisplayNameOptions::default(),
    )
    .map_err(LocaleNameError::Data)?;
    name.as_borrowed()
        .try_write_to_string()
        .map(|text| text.into_owned())
        .map_err(|_| LocaleNameError::Unavailable(target))
}

/// Format a Fluent-facing language identifier with ICU4X's English name data.
///
/// # Errors
///
/// Returns an error when ICU4X rejects the syntax, the identifier falls outside
/// the catalog scope, or ICU4X cannot supply a name.
pub fn locale_english_name(locale: &LanguageIdentifier) -> Result<String, LocaleNameError> {
    locale_name(locale, &locale!("en"))
}

pub(crate) fn locale_name(
    locale: &LanguageIdentifier,
    display_locale: &Locale,
) -> Result<String, LocaleNameError> {
    let id =
        locale
            .to_string()
            .parse()
            .map_err(|source| LocaleNameError::UnsupportedIdentifier {
                locale: locale.clone(),
                source,
            })?;
    icu_locale_name(&id, display_locale)
}

/// The reason ICU4X could not format a locale name.
#[derive(Debug)]
#[non_exhaustive]
pub enum LocaleNameError {
    /// ICU4X rejected the syntax of a Fluent identifier.
    UnsupportedIdentifier {
        /// The Fluent identifier passed to the name formatter.
        locale: LanguageIdentifier,
        /// The error returned by the ICU4X parser.
        source: icu_locale::ParseError,
    },
    /// The ICU4X name data failed to load.
    Data(icu_provider::DataError),
    /// ICU4X could not name every component of the locale.
    Unavailable(IcuLanguageIdentifier),
    /// The identifier contains components outside the current catalog scope.
    OutOfScope(IcuLanguageIdentifier),
}
impl std::fmt::Display for LocaleNameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedIdentifier { locale, source } => {
                write!(f, "ICU cannot parse locale '{locale}': {source}")
            }
            Self::Data(error) => error.fmt(f),
            Self::Unavailable(locale) => write!(f, "ICU English name unavailable for {locale}"),
            Self::OutOfScope(locale) => write!(f, "locale outside current data scope: {locale}"),
        }
    }
}
impl std::error::Error for LocaleNameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::UnsupportedIdentifier { source, .. } => Some(source),
            Self::Data(error) => Some(error),
            Self::Unavailable(_) | Self::OutOfScope(_) => None,
        }
    }
}

/// Invalid syntax and valid but unselected locale identifiers remain distinct.
#[derive(Debug)]
pub enum LocaleConversionError {
    Invalid {
        input: String,
        source: icu_locale::ParseError,
    },
    Unsupported(LanguageIdentifier),
    OutOfScope(LanguageIdentifier),
}
impl std::fmt::Display for LocaleConversionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid { input, source } => write!(f, "invalid locale '{input}': {source}"),
            Self::Unsupported(locale) => write!(f, "unsupported locale: {locale}"),
            Self::OutOfScope(locale) => write!(f, "locale outside current data scope: {locale}"),
        }
    }
}
impl std::error::Error for LocaleConversionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Invalid { source, .. } => Some(source),
            Self::Unsupported(_) | Self::OutOfScope(_) => None,
        }
    }
}
