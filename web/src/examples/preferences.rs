use dioxus::prelude::*;
use es_fluent::{EsFluent, FluentLocalizer, FluentLocalizerExt as _};
use es_fluent_manager_dioxus::use_i18n;
use iso_types::{
    CalendarAlgorithm, HijriCalendarAlgorithm, HourCycle, IntoEnumIterator as _,
    Iso3166_1 as Country, Iso8601Weekday, MeasurementSystem,
};

use crate::{
    components::{CatalogFact, CountryPicker, DemoFrame, Fact},
    i18n::Ui,
    site::Page,
};

#[derive(EsFluent)]
enum PreferenceName {
    Clock12,
    Clock12ZeroBased,
    Clock24,
    Buddhist,
    Chinese,
    Coptic,
    Dangi,
    Ethioaa,
    Ethiopic,
    Gregorian,
    Hebrew,
    Indian,
    Hijri,
    HijriCivil,
    HijriTabular,
    HijriSighted,
    HijriUmmAlQura,
    Iso8601,
    Japanese,
    Persian,
    RepublicOfChina,
    Metric,
    UsCustomary,
    BritishImperial,
}

fn hour_cycle_label(value: HourCycle) -> Option<PreferenceName> {
    Some(match value {
        HourCycle::H12 | HourCycle::Clock12 => PreferenceName::Clock12,
        HourCycle::H11 => PreferenceName::Clock12ZeroBased,
        HourCycle::H23 | HourCycle::Clock24 => PreferenceName::Clock24,
        _ => return None,
    })
}

fn calendar_label(value: CalendarAlgorithm) -> Option<PreferenceName> {
    Some(match value {
        CalendarAlgorithm::Buddhist => PreferenceName::Buddhist,
        CalendarAlgorithm::Chinese => PreferenceName::Chinese,
        CalendarAlgorithm::Coptic => PreferenceName::Coptic,
        CalendarAlgorithm::Dangi => PreferenceName::Dangi,
        CalendarAlgorithm::Ethioaa => PreferenceName::Ethioaa,
        CalendarAlgorithm::Ethiopic => PreferenceName::Ethiopic,
        CalendarAlgorithm::Gregory => PreferenceName::Gregorian,
        CalendarAlgorithm::Hebrew => PreferenceName::Hebrew,
        CalendarAlgorithm::Indian => PreferenceName::Indian,
        CalendarAlgorithm::Hijri(None) => PreferenceName::Hijri,
        CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Civil)) => PreferenceName::HijriCivil,
        CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Tbla)) => {
            PreferenceName::HijriTabular
        }
        CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Rgsa)) => {
            PreferenceName::HijriSighted
        }
        CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Umalqura)) => {
            PreferenceName::HijriUmmAlQura
        }
        CalendarAlgorithm::Iso8601 => PreferenceName::Iso8601,
        CalendarAlgorithm::Japanese => PreferenceName::Japanese,
        CalendarAlgorithm::Persian => PreferenceName::Persian,
        CalendarAlgorithm::Roc => PreferenceName::RepublicOfChina,
        _ => return None,
    })
}

fn measurement_label(value: MeasurementSystem) -> Option<PreferenceName> {
    Some(match value {
        MeasurementSystem::Metric => PreferenceName::Metric,
        MeasurementSystem::USSystem => PreferenceName::UsCustomary,
        MeasurementSystem::UKSystem => PreferenceName::BritishImperial,
        _ => return None,
    })
}

fn localize_preference<T: std::fmt::Debug + Copy>(
    i18n: &impl FluentLocalizer,
    value: T,
    label: fn(T) -> Option<PreferenceName>,
) -> String {
    label(value).map_or_else(
        || format!("{value:?}"),
        |label| i18n.localize_message(&label),
    )
}

#[component]
pub(crate) fn Demo() -> Element {
    let i18n = use_i18n()?;
    let country = use_signal(|| Country::Us);
    let mut locale = use_signal(|| "ar-MA".to_owned());
    let numbering = iso_types::numbering_preferences(&locale());
    let prefs = country().regional_preferences();
    let weekend = Iso8601Weekday::iter()
        .filter(|day| prefs.week.is_weekend(*day))
        .map(|day| i18n.localize_message(&day))
        .collect::<Vec<_>>()
        .join(", ");
    let calendars = prefs
        .preferred_calendars
        .iter()
        .copied()
        .map(|value| localize_preference(&i18n, value, calendar_label))
        .collect::<Vec<_>>()
        .join(", ");
    rsx! {
        DemoFrame { page: Page::Preferences, description: Ui::PreferencesIntro, source: include_str!("preferences.rs"),
            CountryPicker { value: country }
            dl { class: "fact-grid", aria_live: "polite",
                Fact { label: Ui::FirstWeekday, value: i18n.localize_message(&prefs.week.first_weekday) }
                Fact { label: Ui::Weekend, value: weekend }
                Fact { label: Ui::MinWeekDays, value: prefs.week.min_week_days.to_string() }
                Fact { label: Ui::HourCycle, value: localize_preference(&i18n, prefs.hour_cycle, hour_cycle_label) }
                Fact { label: Ui::Calendars, value: calendars }
                Fact { label: Ui::MeasurementSystem, value: localize_preference(&i18n, prefs.measurement_system, measurement_label) }
                Fact { label: Ui::TemperatureSystem, value: localize_preference(&i18n, prefs.temperature_measurement_system, measurement_label) }
                Fact { label: Ui::Paper, value: prefs.paper_size.iso216().map_or_else(|| i18n.localize_message(&prefs.paper_size), |paper| format!("{} · {} × {} mm", paper.code(), paper.width_mm(), paper.height_mm())) }
            }
            label { class: "catalog-control", r#for: "numbering-locale", span { class: "control-label", "{i18n.localize_message(&Ui::Locale)}" }
                input { id: "numbering-locale", value: locale, oninput: move |event| locale.set(event.value()) }
            }
            if let Ok(prefs) = numbering {
                dl { class: "fact-grid", aria_live: "polite",
                    CatalogFact::<iso_types::NumberingSystem> { label: Ui::DefaultNumbering, values: vec![prefs.default] }
                    CatalogFact::<iso_types::NumberingSystem> { label: Ui::NativeNumbering, values: vec![prefs.native] }
                    CatalogFact::<iso_types::NumberingSystem> { label: Ui::TraditionalNumbering, values: vec![prefs.traditional] }
                    CatalogFact::<iso_types::NumberingSystem> { label: Ui::FinanceNumbering, values: vec![prefs.finance] }
                }
            } else { p { role: "status", "{i18n.localize_message(&Ui::InvalidLocale)}" } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{DemoLanguage, test_manager};

    #[test]
    fn dioxus_localizes_all_used_icu_preference_values() {
        let i18n = test_manager();
        let us = Country::Us.regional_preferences();
        assert_eq!(
            localize_preference(&i18n, us.hour_cycle, hour_cycle_label),
            "12-hour clock"
        );
        i18n.select_language(DemoLanguage::FrFr).unwrap();
        assert_eq!(
            localize_preference(&i18n, us.hour_cycle, hour_cycle_label),
            "Horloge sur 12 heures"
        );
        for country in Country::iter() {
            let prefs = country.regional_preferences();
            for label in [
                hour_cycle_label(prefs.hour_cycle),
                measurement_label(prefs.measurement_system),
                measurement_label(prefs.temperature_measurement_system),
            ]
            .into_iter()
            .chain(
                prefs
                    .preferred_calendars
                    .iter()
                    .copied()
                    .map(calendar_label),
            ) {
                assert!(
                    label
                        .and_then(|label| i18n.try_localize_message(&label))
                        .is_some(),
                    "{}",
                    country.code()
                );
            }
        }
        assert_eq!(
            localize_preference(&i18n, CalendarAlgorithm::Gregory, calendar_label),
            "Calendrier grégorien"
        );
    }
}
