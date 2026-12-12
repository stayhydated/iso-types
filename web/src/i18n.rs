use es_fluent::EsFluent;

es_fluent_manager_dioxus::define_i18n_module!();

#[iso_types::iso_locale]
pub(crate) enum DemoLanguage {}

#[cfg(test)]
pub(crate) fn test_manager() -> es_fluent_manager_dioxus::DioxusAssetI18n {
    use es_fluent_manager_dioxus::{DioxusAssetI18n, LanguageSelectionPolicy};
    use std::task::{Context, Poll, Waker};

    let mut load = std::pin::pin!(DioxusAssetI18n::load_discovered_modules(
        DemoLanguage::EnUs,
        LanguageSelectionPolicy::Strict,
    ));
    let Poll::Ready(result) = load.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
        panic!("native Dioxus locale files load synchronously");
    };
    result.expect("load registered web Fluent assets")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, EsFluent)]
pub(crate) enum Ui {
    Examples,
    Intro,
    Language,
    CatalogLabels,
    Country,
    Subdivision,
    Kind,
    Parent,
    Children,
    None,
    NoData,
    Source,
    Search,
    NoMatches,
    GeographyIntro,
    AddressesIntro,
    Required,
    Optional,
    Template,
    PostalExamples,
    AddressNote,
    CurrenciesIntro,
    Currency,
    RestrictToCountry,
    AllCurrencies,
    DetectedCountry,
    Digits,
    CashDigits,
    CashRounding,
    CurrencyCountries,
    CurrencyNote,
    LanguagesIntro,
    LanguageCode,
    Script,
    Direction,
    LeftToRight,
    RightToLeft,
    Population,
    Status,
    LanguageNote,
    UnitsIntro,
    FromUnit,
    ToUnit,
    Quantity,
    Result,
    InvalidNumber,
    IncompatibleUnits,
    Usage,
    Threshold,
    Components,
    Skeleton,
    UnitNote,
    PreferencesIntro,
    FirstWeekday,
    Weekend,
    MinWeekDays,
    HourCycle,
    Calendars,
    MeasurementSystem,
    TemperatureSystem,
    Paper,
    RegionsIntro,
    Region,
    Level,
    Countries,
    TimeZonesIntro,
    TimeZone,
    Instant,
    ZonedTime,
    ZoneName,
    InvalidInstant,
    ZoneUnavailable,
    PhoneIntro,
    CallingCodes,
    CallingCode,
    PhoneNumber,
    InvalidPhone,
    SharedCountries,
    GlobalCode,
    OutsideCountryCatalog,
    CatalogsIntro,
    Catalog,
    Code,
    Name,
    ParseInput,
    UnknownCode,
    Filter,
    Subset,
    Macrolanguage,
    Members,
    LanguageGroup,
    Locale,
    DefaultNumbering,
    NativeNumbering,
    TraditionalNumbering,
    FinanceNumbering,
    InvalidLocale,
    TradeCodes,
    RegistriesIntro,
    Iban,
    BankIdentifier,
    BranchIdentifier,
    InvalidIban,
    IbanNote,
    LocationCode,
    LocationName,
    Functions,
    Coordinates,
    LocationNote,
    MicRegistry,
    MicNote,
    MicCsv,
    AsOf,
    InvalidDate,
    MarketName,
    OperatingMic,
}

#[derive(EsFluent)]
pub(crate) struct QuantityResult<'a> {
    pub(crate) amount: f64,
    pub(crate) unit: &'a str,
}

#[derive(EsFluent)]
pub(crate) struct CatalogCount {
    pub(crate) visible: i64,
    pub(crate) total: i64,
}
