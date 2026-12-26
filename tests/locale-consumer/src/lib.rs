//! Real consumer coverage for renamed dependencies and configured locale enums.
#[cfg(test)]
es_fluent_manager_embedded::define_i18n_module!();

#[cfg(test)]
mod locale_switching;

#[codes::iso_locale]
pub enum Languages {}

// Raw identifiers must register the same type name at build time and runtime.
#[codes::iso_locale(custom)]
pub enum r#CustomLabels {}

#[codes::iso_enum(standard = "639-1")]
pub enum AllLanguages {}

#[codes::iso_enum(standard = "4217", codes = ["USD", "JPY"])]
pub enum Payments {}

#[codes::iso_enum(standard = "3166-2", codes = ["US-CA", "CA-QC"])]
pub enum DeliveryAreas {}

#[codes::iso_enum(standard = "units", codes = ["meter", "foot"])]
pub enum Distances {}

#[codes::iso_enum(standard = "3166-2", country = "US")]
pub enum UsSubdivisions {}

#[codes::iso_enum(standard = "units", category = "length")]
pub enum LengthUnits {}

#[codes::iso_enum(standard = "unit-preferences", category = "temperature")]
pub enum TemperatureUsages {}

#[codes::iso_enum(standard = "time-zones", codes = ["America/New_York", "Etc/UTC"])]
pub enum Zones {}

#[codes::iso_enum(standard = "calling-codes", codes = ["+1", "+44"])]
pub enum PhonePrefixes {}

#[cfg(test)]
const CONFIGURED_LOCALES: &[Languages] = <Languages as codes::VariantArray>::VARIANTS;

#[cfg(test)]
const CONFIGURED_DEFAULT_CODE: &str = Languages::EnUs.into_str();

#[cfg(test)]
mod tests {
    use super::*;
    use codes::{EnumCount as _, IntoEnumIterator as _, VariantArray as _};
    use es_fluent::FluentMessage;
    use es_fluent_manager_core::I18nModuleRegistration;

    #[test]
    fn subset_errors_preserve_the_rejected_spelling() {
        assert_eq!("840".parse::<Payments>().unwrap(), Payments::Usd);
        for input in ["978", "EUR", "invalid!"] {
            assert_eq!(
                input.parse::<Payments>().unwrap_err(),
                codes::ParseIsoCodeError {
                    standard: "4217",
                    input: input.to_owned(),
                }
            );
        }
        assert_eq!(
            Payments::try_from(codes::Iso4217::Eur).unwrap_err().input,
            "EUR"
        );
    }

    #[test]
    fn country_and_category_filters_work_through_the_renamed_facade() {
        assert_eq!(UsSubdivisions::COUNT, 51);
        assert!(
            UsSubdivisions::VARIANTS
                .iter()
                .all(|v| v.catalog_value().country() == codes::Iso3166_1::Us)
        );
        assert!("CA-QC".parse::<UsSubdivisions>().is_err());
        assert!(
            LengthUnits::VARIANTS
                .iter()
                .all(|v| v.catalog_value().category() == codes::UnitCategory::Length)
        );
        assert!("kilogram".parse::<LengthUnits>().is_err());
        assert_eq!(TemperatureUsages::COUNT, 2);
        assert_eq!(PhonePrefixes::C1.catalog_value().number(), 1);
        assert_eq!(Zones::AmericaNewYork.catalog_value().bcp47(), Some("usnyc"));
        let module = inventory::iter::<&'static dyn I18nModuleRegistration>()
            .find(|entry| entry.data().owner == "iso-types")
            .unwrap();
        let localizer = module.create_localizer(&codes::langid!("en")).unwrap();
        assert_eq!(
            Zones::AmericaNewYork
                .to_fluent_string_with(&mut |key, _| localizer.localize(key, None).unwrap()),
            Zones::AmericaNewYork.english_name()
        );
    }

    #[test]
    fn renamed_facade_supports_currency_geography_and_measurement_subsets() {
        assert_eq!(Payments::Usd.catalog_value().fraction_digits(), 2);
        assert_eq!(
            DeliveryAreas::UsCa.catalog_value().country(),
            codes::Iso3166_1::Us
        );
        assert_eq!(
            DeliveryAreas::CaQc.catalog_value().kind(),
            codes::SubdivisionKind::Province
        );
        assert_eq!(
            Distances::Foot.catalog_value().category(),
            codes::UnitCategory::Length
        );
        let meters = Distances::Foot
            .catalog_value()
            .convert(1.0, codes::MeasurementUnit::Meter)
            .unwrap();
        assert!((meters - 0.3048).abs() < 1e-12);
        let module = inventory::iter::<&'static dyn I18nModuleRegistration>()
            .find(|entry| entry.data().owner == "iso-types")
            .unwrap();
        let localizer = module.create_localizer(&codes::langid!("en")).unwrap();
        for (message, expected) in [
            (&Payments::Usd as &dyn FluentMessage, "US dollar"),
            (&DeliveryAreas::UsCa as &dyn FluentMessage, "California"),
            (&Distances::Meter as &dyn FluentMessage, "meters"),
        ] {
            let actual =
                message.to_fluent_string_with(&mut |key, _| localizer.localize(key, None).unwrap());
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn renamed_facade_supports_both_macros_and_locale_conversions() {
        assert_eq!(Languages::default(), Languages::EnUs);
        assert_eq!(CONFIGURED_LOCALES.len(), 4);
        assert_eq!(Languages::COUNT, 4);
        assert_eq!(Languages::iter().collect::<Vec<_>>(), CONFIGURED_LOCALES);
        assert_eq!(Languages::from_repr(0), Some(Languages::En));
        assert_eq!(Languages::from_repr(4), None);
        assert_eq!(CONFIGURED_DEFAULT_CODE, "en-US");
        for &locale in CONFIGURED_LOCALES {
            assert_eq!(Into::<&'static str>::into(locale), locale.code());
        }
        assert_eq!("fr-fr".parse::<Languages>().unwrap(), Languages::FrFr);
        assert_eq!("eng-US".parse::<Languages>().unwrap(), Languages::EnUs);
        assert_eq!(
            codes::icu_locale::LanguageIdentifier::from(Languages::FrFr),
            codes::icu_locale::langid!("fr-FR")
        );
        assert_eq!(
            Languages::try_from(codes::icu_locale::langid!("eng-US")).unwrap(),
            Languages::EnUs
        );
        assert_eq!(
            codes::LanguageIdentifier::from(&Languages::ZhHantTw),
            codes::langid!("zh-Hant-TW")
        );
        assert_eq!(
            Languages::try_from(codes::langid!("en-US")).unwrap(),
            Languages::EnUs
        );
        assert_eq!(
            Languages::try_from(&codes::langid!("fr-FR")).unwrap(),
            Languages::FrFr
        );
        assert!(matches!(
            "invalid!".parse::<Languages>(),
            Err(codes::LocaleConversionError::Invalid { .. })
        ));
        assert!(matches!(
            "de".parse::<Languages>(),
            Err(codes::LocaleConversionError::Unsupported(_))
        ));
        for code in ["iw-IL", "sh", "en-BU", "de-DE-1901", "la", "en-Goth"] {
            assert!(
                matches!(
                    code.parse::<Languages>(),
                    Err(codes::LocaleConversionError::OutOfScope(_))
                ),
                "{code}"
            );
        }
        assert_eq!(AllLanguages::VARIANTS.len(), codes::Iso6391::COUNT);
        assert_eq!("eng".parse::<AllLanguages>().unwrap(), AllLanguages::En);
        assert_eq!(
            Languages::ZhHantTw.to_string(),
            "Traditional Chinese (Taiwan)"
        );
    }

    #[test]
    fn builtin_locale_fluent_and_display_agree_for_every_configured_locale() {
        let module = inventory::iter::<&'static dyn I18nModuleRegistration>()
            .find(|m| m.data().owner == "iso-types")
            .unwrap();
        let localizer = module.create_localizer(&codes::langid!("en-US")).unwrap();
        for locale in Languages::VARIANTS {
            let actual =
                locale.to_fluent_string_with(&mut |key, _| localizer.localize(key, None).unwrap());
            assert_eq!(actual, locale.to_string());
        }
    }

    #[test]
    fn only_custom_locale_labels_register_application_ftl_keys() {
        let registered = es_fluent::registry::get_all_ftl_type_infos;
        assert!(!registered().any(|entry| entry.type_name() == "Languages"));
        let info = registered()
            .find(|entry| entry.type_name() == "CustomLabels")
            .unwrap();
        assert_eq!(info.variants().len(), 4);
        let mut key = None;
        CustomLabels::FrFr.to_fluent_string_with(&mut |actual, _| {
            key = Some(actual);
            "French label".to_owned()
        });
        let key = key.unwrap();
        assert_eq!(key.owner(), "iso-types-locale-consumer");
        assert_eq!(key.domain(), "iso-types-locale-consumer");
        assert_eq!(key.id(), "fr-FR");
    }
}

#[cfg(test)]
mod hygiene {
    // Application names must not capture paths emitted by either macro.
    mod core {}
    mod std {}
    type String = ();
    type Result = ();
    type Box = ();
    struct None;
    struct Some;

    #[codes::iso_enum(standard = "639-1", codes = ["en", "fr"])]
    #[derive(
        codes::strum::VariantArray,
        codes::strum::EnumIter,
        codes::strum::EnumCount,
        codes::strum::FromRepr,
        codes::strum::IntoStaticStr,
    )]
    #[strum(crate = "::codes::strum", const_into_str)]
    pub enum r#PickerLanguages {}

    #[codes::iso_locale]
    #[strum(crate = "::codes::strum")]
    pub enum r#ConfiguredLanguages {}

    #[codes::iso_enum(standard = "639-1", codes = ["en"])]
    #[cfg(any())]
    pub enum DisabledLanguages {}

    #[test]
    fn application_names_do_not_capture_generated_traits_or_types() {
        use codes::{EnumCount as _, IntoEnumIterator as _, VariantArray as _};
        let _: (String, Result, Box, None, Some) = ((), (), (), None, Some);
        assert_eq!(
            PickerLanguages::VARIANTS,
            &[PickerLanguages::En, PickerLanguages::Fr]
        );
        assert_eq!(
            PickerLanguages::iter().collect::<::std::vec::Vec<_>>(),
            PickerLanguages::VARIANTS
        );
        assert_eq!(ConfiguredLanguages::VARIANTS.len(), 4);
        assert_eq!(PickerLanguages::COUNT, 2);
        assert_eq!(
            PickerLanguages::from_repr(1),
            Option::Some(PickerLanguages::Fr)
        );
        assert_eq!(PickerLanguages::Fr.into_str(), "fr");
        assert_eq!(ConfiguredLanguages::COUNT, 4);
        assert_eq!(ConfiguredLanguages::EnUs.into_str(), "en-US");
        assert_eq!(
            "en".parse::<PickerLanguages>().unwrap(),
            PickerLanguages::En
        );
        assert_eq!(PickerLanguages::Fr.to_string(), "French");
        assert_eq!(ConfiguredLanguages::default(), ConfiguredLanguages::EnUs);
        assert_eq!(
            "eng-US".parse::<ConfiguredLanguages>().unwrap(),
            ConfiguredLanguages::EnUs
        );
        assert_eq!(
            codes::LanguageIdentifier::from(ConfiguredLanguages::EnUs),
            codes::langid!("en-US")
        );
        assert_eq!(codes::langid!("de-1901").to_string(), "de-1901");
        let module =
            inventory::iter::<&'static dyn es_fluent_manager_core::I18nModuleRegistration>()
                .find(|entry| entry.data().owner == "iso-types")
                .unwrap();
        let localizer = module.create_localizer(&codes::langid!("en")).unwrap();
        assert_eq!(
            es_fluent::FluentMessage::to_fluent_string_with(&PickerLanguages::En, &mut |key, _| {
                localizer.localize(key, Option::None).unwrap()
            }),
            "English"
        );
    }
}
