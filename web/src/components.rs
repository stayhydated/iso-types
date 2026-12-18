use dioxus::prelude::*;
use es_fluent::{FluentLocalizer, FluentLocalizerExt as _, FluentMessage};
use es_fluent_manager_dioxus::use_i18n;
use iso_types::{IntoEnumIterator as _, Iso3166_1, IsoCode};
use stayhydated_dioxus::{
    CodeBlock, NavigationTarget, StayhydatedProjectPageMetadata, StayhydatedProjectPortalShell,
    locale,
    select::{SearchableSelect, SelectItem},
};

use crate::{
    i18n::{DemoLanguage, Ui},
    site::{PROJECT, Page, Route, VERSION},
    visuals,
};

#[component]
pub(crate) fn ExampleShell(
    title: Ui,
    description: Ui,
    page: Option<Page>,
    children: Element,
) -> Element {
    let i18n = use_i18n()?;
    let heading = page.map_or_else(
        || i18n.localize_message(&title),
        |page| i18n.localize_message(&page),
    );
    let description = i18n.localize_message(&description);
    let selected = use_memo({
        let i18n = i18n.clone();
        move || Some(DemoLanguage::try_from(i18n.requested_language()).unwrap_or_default())
    });
    let languages = use_hook(|| locale::items(DemoLanguage::iter()));
    let content_language = i18n.requested_language().to_string();
    let switch = i18n.clone();
    rsx! {
        StayhydatedProjectPageMetadata { project: PROJECT, page_title: heading.clone(), description: description.clone() }
        StayhydatedProjectPortalShell { project: PROJECT, version: VERSION, home: NavigationTarget::Internal(Route::Home {}),
            div { class: "catalog-workbench", lang: content_language,
                nav { class: "example-toolbar", aria_label: i18n.localize_message(&Ui::Examples),
                    Link { to: Route::Gallery {}, "← {i18n.localize_message(&Ui::Examples)}" }
                    div { class: "locale-picker",
                        SearchableSelect::<DemoLanguage> {
                            items: languages, value: Some(selected.into()),
                            option_language: |language: DemoLanguage| language.code(),
                            aria_label: i18n.localize_message(&Ui::Language),
                            placeholder: i18n.localize_message(&Ui::Search), empty_message: i18n.localize_message(&Ui::NoMatches),
                            on_value_change: move |next: Option<DemoLanguage>| { if let Some(next) = next { let _ = switch.select_language(next); } },
                        }
                    }
                }
                header { class: "example-heading",
                    if let Some(page) = page { img { class: "example-area-icon", src: visuals::page_icon(page), alt: "", aria_hidden: "true", width: 40, height: 40 } }
                    h2 { "{heading}" } p { "{description}" }
                }
                {children}
                p { class: "data-note", "{i18n.localize_message(&Ui::CatalogLabels)}" }
            }
        }
    }
}

#[component]
pub(crate) fn DemoFrame(
    page: Page,
    description: Ui,
    source: &'static str,
    children: Element,
) -> Element {
    let i18n = use_i18n()?;
    rsx! {
        ExampleShell { title: Ui::Examples, description, page,
            div { class: "example-content", {children} }
            details { class: "example-source", summary { "{i18n.localize_message(&Ui::Source)}" } CodeBlock { code: source } }
        }
    }
}

#[component]
pub(crate) fn CatalogSelect<T: IsoCode + FluentMessage + 'static>(
    label: Ui,
    value: ReadSignal<T>,
    values: Vec<T>,
    on_change: EventHandler<T>,
) -> Element {
    let i18n = use_i18n()?;
    let selected = use_memo(move || Some(value()));
    let items = values
        .into_iter()
        .map(|v| {
            SelectItem::new(v, format!("{} · {}", v.code(), i18n.localize_message(&v)))
                .with_icon(visuals::for_value(v))
        })
        .collect();
    rsx! {
        div { class: "catalog-control",
            span { class: "control-label", "{i18n.localize_message(&label)}" }
            SearchableSelect::<T> {
                items, value: Some(selected.into()), aria_label: i18n.localize_message(&label),
                placeholder: i18n.localize_message(&Ui::Search), empty_message: i18n.localize_message(&Ui::NoMatches),
                on_value_change: move |next| { if let Some(next) = next { on_change.call(next); } },
            }
        }
    }
}

#[component]
pub(crate) fn CountryPicker(value: Signal<Iso3166_1>) -> Element {
    let mut value = value;
    rsx! { CatalogSelect::<Iso3166_1> { label: Ui::Country, value, values: Iso3166_1::iter().collect(), on_change: move |next| value.set(next) } }
}

#[component]
pub(crate) fn Fact(
    label: Ui,
    value: String,
    #[props(default)] symbol: Option<visuals::Icon>,
) -> Element {
    let i18n = use_i18n()?;
    let symbol = symbol.or_else(|| visuals::detail_icon(label));
    rsx! { div { class: "catalog-fact", dt {
        if let Some(symbol) = symbol { img { src: visuals::icon(symbol), alt: "", aria_hidden: "true", width: 20, height: 20 } }
        "{i18n.localize_message(&label)}"
    } dd { "{value}" } } }
}

#[component]
pub(crate) fn Identity<T: IsoCode + FluentMessage + 'static>(value: T, caption: String) -> Element {
    let i18n = use_i18n()?;
    rsx! {
        div { class: "catalog-identity",
            img { src: visuals::for_value(value), alt: "", aria_hidden: "true", width: 56, height: 56 }
            div { small { "{caption}" } strong { "{i18n.localize_message(&value)}" } code { "{value.code()}" } }
        }
    }
}

#[component]
pub(crate) fn CatalogChips<T: IsoCode + FluentMessage + 'static>(values: Vec<T>) -> Element {
    let i18n = use_i18n()?;
    rsx! { ul { class: "catalog-chips",
        for value in values { li { key: "{value.code()}",
            img { src: visuals::for_value(value), alt: "", aria_hidden: "true", width: 24, height: 24, loading: "lazy", decoding: "async" }
            span { "{i18n.localize_message(&value)}" } code { "{value.code()}" }
        } }
    } }
}

#[component]
pub(crate) fn CatalogFact<T: IsoCode + FluentMessage + 'static>(
    label: Ui,
    values: Vec<T>,
) -> Element {
    let i18n = use_i18n()?;
    let wide = values.len() > 2;
    rsx! { div { class: if wide { "catalog-fact catalog-list-fact" } else { "catalog-fact" }, dt {
        if let Some(symbol) = visuals::detail_icon(label) { img { src: visuals::icon(symbol), alt: "", aria_hidden: "true", width: 20, height: 20 } }
        "{i18n.localize_message(&label)}"
    } dd {
        if values.is_empty() { "{i18n.localize_message(&Ui::None)}" }
        else { CatalogChips::<T> { values } }
    } } }
}

pub(crate) fn names<T: IsoCode + FluentMessage>(
    values: &[T],
    i18n: &impl FluentLocalizer,
) -> String {
    values
        .iter()
        .map(|v| format!("{} · {}", v.code(), i18n.localize_message(v)))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_interface_languages_name_themselves() {
        let mut labels = locale::items(DemoLanguage::iter())
            .into_iter()
            .map(|option| (option.value.code(), option.label))
            .collect::<Vec<_>>();
        labels.sort_unstable();
        assert_eq!(
            labels,
            [
                ("en-US", "English".to_owned()),
                ("fr-FR", "Français".to_owned()),
            ]
        );
    }
}
