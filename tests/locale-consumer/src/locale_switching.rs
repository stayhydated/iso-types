use std::collections::HashMap;

use codes::{IsoCode, VariantArray as _};
use es_fluent::{FluentLocalizerExt as _, FluentMessage};
use es_fluent_manager_embedded::EmbeddedI18n;

use super::{AllLanguages, CustomLabels, DeliveryAreas, Distances, Languages, Payments, Zones};

fn catalog_fixture(resource: &str) -> HashMap<&str, &str> {
    resource
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            line.split_once(" = ")
                .expect("generated literal Fluent label")
        })
        .collect()
}

macro_rules! french_resource {
    ($standard:literal) => {
        include_str!(concat!(
            "../../../crates/iso-types/i18n/fr-FR/iso-types/",
            $standard,
            ".ftl"
        ))
    };
}

fn verify_catalog<T: IsoCode + FluentMessage>(
    i18n: &EmbeddedI18n,
    resource: &str,
    french: bool,
    message_id: impl Fn(T) -> &'static str,
) -> usize {
    let translations = catalog_fixture(resource);
    let mut matched = 0;
    for &value in T::VARIANTS {
        let id = message_id(value);
        let english = value.english_name();
        let translated = translations.get(id).copied();
        matched += usize::from(translated.is_some());
        let expected = if french {
            translated.unwrap_or(english)
        } else {
            english
        };
        assert_eq!(
            i18n.try_localize_message(&value).as_deref(),
            Some(expected),
            "{} {}",
            T::STANDARD,
            value.code(),
        );
        assert!(
            value
                .code()
                .parse::<T>()
                .is_ok_and(|parsed| parsed == value)
        );
    }
    assert_eq!(
        matched,
        translations.len(),
        "{} resource coverage",
        T::STANDARD
    );
    T::VARIANTS.len()
}

fn verify_catalogs(i18n: &EmbeddedI18n, french: bool) -> usize {
    let mut checked = 0;
    macro_rules! check {
        ($type:ident, $standard:literal) => {
            checked += verify_catalog(
                i18n,
                french_resource!($standard),
                french,
                codes::$type::message_id,
            );
        };
        ($type:ident) => {
            checked += verify_catalog(i18n, "", french, codes::$type::message_id);
        };
    }
    check!(Iso6391, "639-1");
    check!(Iso6392, "639-2");
    check!(Iso6393, "639-3");
    check!(Iso6395, "639-5");
    check!(Iso3166_1, "3166-1");
    check!(Iso3166_2, "3166-2");
    check!(Iso4217, "4217");
    check!(Iso15924, "15924");
    check!(Iso5218, "5218");
    check!(Iso8601Weekday, "8601-weekday");
    check!(Iso8601Month, "8601-month");
    check!(MeasurementUnit, "units");
    check!(GeographicRegion, "regions");
    check!(TimeZoneId, "time-zones");
    check!(UnitUsage, "unit-preferences");
    check!(AddressField, "address-fields");
    check!(AddressFieldLabel, "address-labels");
    check!(NumberingSystem, "numbering-systems");
    check!(TradeUnit, "trade-units");
    check!(PackagingType, "packaging");
    check!(Iso216);
    check!(CallingCode);
    checked
}

fn verify_metadata(i18n: &EmbeddedI18n, french: bool) {
    macro_rules! check {
        ($type:ident, $category:literal) => {
            let translations = catalog_fixture(french_resource!($category));
            for &value in codes::$type::VARIANTS {
                let id = format!("iso-meta-{}-{value:?}", $category);
                let english = value.into_str();
                let expected = if french {
                    translations.get(id.as_str()).copied().unwrap_or(english)
                } else {
                    english
                };
                assert_eq!(
                    i18n.try_localize_message(&value).as_deref(),
                    Some(expected),
                    "{id}"
                );
            }
        };
    }
    check!(SubdivisionKind, "subdivision-kind");
    check!(UnitCategory, "unit-category");
    check!(GeographicRegionLevel, "region-level");
    check!(LanguageStatus, "language-status");
    check!(NumberingSystemKind, "numbering-system-kind");
    check!(PaperSize, "paper-size");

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
        assert_eq!(verify_catalogs(&i18n, french), 9_420);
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
    assert_eq!(i18n.localize_message(&DeliveryAreas::UsCa), "California");
}
