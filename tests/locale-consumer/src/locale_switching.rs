use codes::{IsoCode, VariantArray as _};
use es_fluent::{FluentLocalizerExt as _, FluentMessage};
use es_fluent_manager_core::I18nModuleRegistration;
use es_fluent_manager_embedded::EmbeddedI18n;

use super::{AllLanguages, CustomLabels, DeliveryAreas, Distances, Languages, Payments, Zones};

fn verify_catalog<T: IsoCode + FluentMessage>(
    locale: &str,
    localize: &impl Fn(&dyn FluentMessage) -> Option<String>,
) -> (usize, usize) {
    let mut translated = 0;
    for &value in T::VARIANTS {
        let label = localize(&value).unwrap_or_default();
        assert!(
            !label.is_empty(),
            "{locale}: {} {}",
            T::STANDARD,
            value.code()
        );
        let english = value.english_name();
        if locale.starts_with("en") || matches!(T::STANDARD, "216" | "calling-codes") {
            assert_eq!(label, english, "{locale}: {} {}", T::STANDARD, value.code());
        }
        translated += usize::from(label != english);
        assert_eq!(
            value.code().parse::<T>().ok().map(IsoCode::code),
            Some(value.code())
        );
    }
    (T::VARIANTS.len(), translated)
}

fn verify_catalogs(locale: &str, localize: impl Fn(&dyn FluentMessage) -> Option<String>) {
    let mut checked = 0;
    let mut translated = 0;
    macro_rules! check {
        ($type:ident) => {
            let (count, changed) = verify_catalog::<codes::$type>(locale, &localize);
            checked += count;
            translated += changed;
        };
    }
    check!(Iso6391);
    check!(Iso6392);
    check!(Iso6393);
    check!(Iso6395);
    check!(Iso3166_1);
    check!(Iso3166_2);
    check!(Iso4217);
    check!(Iso15924);
    check!(Iso5218);
    check!(Iso8601Weekday);
    check!(Iso8601Month);
    check!(MeasurementUnit);
    check!(GeographicRegion);
    check!(TimeZoneId);
    check!(UnitUsage);
    check!(AddressField);
    check!(AddressFieldLabel);
    check!(NumberingSystem);
    check!(TradeUnit);
    check!(PackagingType);
    check!(Iso216);
    check!(CallingCode);
    assert_eq!(checked, 9_406);
    if !locale.starts_with("en") {
        assert!(
            translated > 0,
            "{locale} must have localized catalog labels"
        );
    }
}

fn verify_metadata(i18n: &EmbeddedI18n, french: bool) {
    macro_rules! check {
        ($type:ident) => {
            for value in codes::$type::VARIANTS {
                assert!(
                    i18n.try_localize_message(value)
                        .is_some_and(|label| !label.is_empty())
                );
            }
        };
    }
    check!(SubdivisionKind);
    check!(UnitCategory);
    check!(GeographicRegionLevel);
    check!(LanguageStatus);
    check!(NumberingSystemKind);
    check!(PaperSize);

    for (value, english, translation) in [
        (
            &codes::LabelSource::Icu4x as &dyn FluentMessage,
            "ICU4X",
            "ICU4X",
        ),
        (&codes::LabelSource::Fluent, "Fluent", "Fluent"),
        (&codes::LabelSource::Cldr, "CLDR", "CLDR"),
        (
            &codes::LabelSource::LibraryOfCongress,
            "Library of Congress",
            "Bibliothèque du Congrès",
        ),
        (&codes::LabelSource::Unece, "UNECE", "CEE-ONU"),
        (&codes::BbanCharacterKind::Numeric, "Numeric", "Numérique"),
        (
            &codes::BbanCharacterKind::Alphabetic,
            "Alphabetic",
            "Alphabétique",
        ),
        (
            &codes::BbanCharacterKind::Alphanumeric,
            "Alphanumeric",
            "Alphanumérique",
        ),
        (&codes::MicKind::Operating, "Operating", "Opérateur"),
        (&codes::MicKind::Segment, "Segment", "Segment"),
        (&codes::MicStatus::Active, "Active", "Actif"),
        (&codes::MicStatus::Expired, "Expired", "Expiré"),
        (&codes::MicStatus::Updated, "Updated", "Mis à jour"),
    ] {
        let expected = if french { translation } else { english };
        assert_eq!(i18n.try_localize_message(value).as_deref(), Some(expected));
    }
}

#[test]
fn every_catalog_and_metadata_value_follows_repeated_language_switches() {
    let _ = codes::i18n::force_link();
    let i18n = EmbeddedI18n::try_new_with_language(Languages::EnUs).unwrap();
    for (locale, french) in [
        (Languages::EnUs, false),
        (Languages::FrFr, true),
        (Languages::ZhHantTw, false),
        (Languages::FrFr, true),
        (Languages::En, false),
    ] {
        i18n.select_language(locale).unwrap();
        verify_catalogs(locale.into_str(), |value| i18n.try_localize_message(value));
        verify_metadata(&i18n, french);
        for target in Languages::VARIANTS {
            let label = i18n.try_localize_message(target);
            assert!(
                label.is_some_and(|label| !label.is_empty()),
                "{locale}: {target}"
            );
        }
    }
}

#[test]
fn catalog_subsets_and_application_locale_labels_follow_the_same_manager() {
    let _ = codes::i18n::force_link();
    let i18n = EmbeddedI18n::try_new_with_language(Languages::EnUs).unwrap();
    for (value, expected) in [
        (&AllLanguages::En as &dyn FluentMessage, "English"),
        (&Payments::Usd, "US dollar"),
        (&DeliveryAreas::UsCa, "California"),
        (&Distances::Meter, "meters"),
        (&Languages::FrFr, "French (France)"),
        (&CustomLabels::FrFr, "French"),
    ] {
        assert_eq!(i18n.localize_message(value), expected);
    }

    i18n.select_language(Languages::FrFr).unwrap();
    for (value, expected) in [
        (&AllLanguages::En as &dyn FluentMessage, "anglais"),
        (&Payments::Usd, "dollar des États-Unis"),
        (&DeliveryAreas::UsCa, "Californie"),
        (&Distances::Meter, "mètres"),
        (&Languages::FrFr, "français (France)"),
        (&CustomLabels::FrFr, "français"),
        (&codes::TradeUnit::C62, "unité"),
        (&codes::PackagingType::Bg, "Sac"),
    ] {
        assert_eq!(i18n.localize_message(value), expected);
    }
    assert_eq!(
        i18n.localize_message(&Zones::AmericaNewYork),
        Zones::AmericaNewYork
            .catalog_value()
            .localized_name(&codes::icu_locale::locale!("fr-FR"))
            .unwrap(),
    );
    for locale in Languages::VARIANTS {
        assert!(!i18n.localize_message(locale).is_empty());
        let custom = CustomLabels::try_from(codes::LanguageIdentifier::from(locale)).unwrap();
        assert!(!i18n.localize_message(&custom).is_empty());
    }

    i18n.select_language(Languages::ZhHantTw).unwrap();
    assert_eq!(i18n.localize_message(&CustomLabels::FrFr), "法文");
    assert_eq!(i18n.localize_message(&Languages::FrFr), "法文（法國）");
    assert_eq!(i18n.localize_message(&DeliveryAreas::UsCa), "加利福尼亞");
}

#[test]
fn every_target_has_catalog_labels_through_the_runtime_module() {
    let _ = codes::i18n::force_link();
    let module = inventory::iter::<&'static dyn I18nModuleRegistration>()
        .find(|registration| registration.data().owner == "iso-types")
        .expect("linked ISO labels module");
    let targets: std::collections::BTreeMap<String, serde_json::Value> =
        serde_json::from_str(include_str!("../../../data/localization/targets.json"))
            .expect("valid target manifest");
    assert_eq!(targets.len(), 30);
    for tag in targets.keys() {
        let locale = codes::parse_language_identifier(tag).expect("current ICU locale");
        assert_eq!(locale.to_string(), *tag);
        let localizer = module.create_localizer(&locale).expect("catalog localizer");
        verify_catalogs(tag, |value| {
            let label = value.to_fluent_string_with(&mut |key, _| {
                localizer.localize(key, None).unwrap_or_default()
            });
            Some(label)
        });
    }

    for (tag, message, expected) in [
        (
            "de-DE",
            &codes::Iso3166_1::Us as &dyn FluentMessage,
            "Vereinigte Staaten",
        ),
        ("ar-SA", &codes::Iso3166_1::Us, "الولايات المتحدة"),
        ("sr-RS", &codes::Iso3166_1::Us, "Сједињене Државе"),
        ("sr-SP", &codes::Iso3166_1::Us, "Сједињене Државе"),
        ("zh-CN", &codes::Iso6391::Fr, "法语"),
        ("zh-TW", &codes::Iso6391::Fr, "法文"),
        ("zh-Hant-TW", &codes::Iso6391::Fr, "法文"),
        ("pt-BR", &codes::Iso4217::Rub, "Rublo russo"),
        ("pt-PT", &codes::Iso4217::Rub, "rublo russo"),
        ("es-ES", &codes::MeasurementUnit::Meter, "metros"),
        ("de-DE", &codes::PackagingType::Bg, "Beutel, Tüte"),
        ("fr", &codes::PackagingType::Bg, "Sac"),
        (
            "ja-JP",
            &codes::PackagingType::Bg,
            codes::PackagingType::Bg.english_name(),
        ),
        (
            "fr-CA",
            &codes::Iso3166_1::Us,
            codes::Iso3166_1::Us.english_name(),
        ),
    ] {
        let localizer = module.create_localizer(&tag.parse().unwrap()).unwrap();
        let label = message
            .to_fluent_string_with(&mut |key, _| localizer.localize(key, None).unwrap_or_default());
        assert_eq!(label, expected, "{tag}");
    }
}
