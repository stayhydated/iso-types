//! Catalog and locale labels for es-fluent managers.
use es_fluent::unic_langid::{LanguageIdentifier, langid};
use es_fluent_manager_core::{
    FluentArgumentMap, I18nModule, I18nModuleDescriptor, I18nModuleRegistration, LocalizationError,
    Localizer, ModuleData, ModuleDomain, StaticFluentMessageKey,
};
use fluent_bundle::{FluentResource, concurrent::FluentBundle};
use std::sync::OnceLock;

mod labels;
mod resources;
use labels::{LABELS, locale_index};
use resources::{ENGLISH_RESOURCES, catalog_english_name};

static DATA: ModuleData = ModuleData {
    name: "iso-types",
    owner: es_fluent_manager_core::__macro::static_domain("iso-types"),
    supported_languages: &[],
    domains: &[ModuleDomain {
        domain: es_fluent_manager_core::__macro::static_domain("iso-types"),
        namespaces: &[],
    }],
};

struct IsoModule;
static MODULE: IsoModule = IsoModule;
inventory::submit! { &MODULE as &dyn I18nModuleRegistration }

impl I18nModuleDescriptor for IsoModule {
    fn data(&self) -> &'static ModuleData {
        &DATA
    }
}
impl I18nModule for IsoModule {
    fn create_localizer(
        &self,
        locale: &LanguageIdentifier,
    ) -> Result<Box<dyn Localizer>, LocalizationError> {
        let tag = locale.to_string();
        Ok(Box::new(CatalogLocalizer {
            locale_index: locale_index(&tag),
            #[cfg(feature = "locales")]
            display_locale: tag.parse().ok(),
        }))
    }
    fn contributes_to_language_selection(&self) -> bool {
        false
    }
}
struct CatalogLocalizer {
    locale_index: Option<u8>,
    #[cfg(feature = "locales")]
    display_locale: Option<icu_locale::Locale>,
}

fn bundle(locale: LanguageIdentifier, resources: &[&str]) -> FluentBundle<FluentResource> {
    let mut bundle = FluentBundle::new_concurrent(vec![locale]);
    bundle.set_use_isolating(false);
    for source in resources {
        let resource =
            FluentResource::try_new((*source).to_owned()).expect("valid ISO catalog FTL");
        bundle
            .add_resource(resource)
            .expect("unique ISO catalog message IDs");
    }
    bundle
}

fn message(bundle: &FluentBundle<FluentResource>, id: &str) -> Option<String> {
    let pattern = bundle.get_message(id)?.value()?;
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, None, &mut errors);
    errors.is_empty().then(|| text.into_owned())
}

struct CatalogLabels {
    rows: &'static str,
    offsets: &'static [u32],
}

impl CatalogLabels {
    fn find(&self, id: &str, locale: u8) -> Option<&'static str> {
        let index = self
            .offsets
            .binary_search_by(|&offset| {
                let row = &self.rows[offset as usize..];
                row.split('\t').next().unwrap_or_default().cmp(id)
            })
            .ok()?;
        let row = self.rows[self.offsets[index] as usize..].lines().next()?;
        let label = row.split('\t').nth(usize::from(locale) + 1)?;
        (!label.is_empty()).then_some(label)
    }
}

impl Localizer for CatalogLocalizer {
    fn localize<'a>(
        &self,
        key: StaticFluentMessageKey,
        _: Option<&FluentArgumentMap<'a>>,
    ) -> Option<String> {
        if key.owner() != DATA.owner || !DATA.owns_domain(key.domain()) {
            return None;
        }
        let id = key.id().as_str();
        #[cfg(feature = "locales")]
        if let Some(locale) = id.strip_prefix("iso-locale-") {
            let locale = locale.parse().ok()?;
            if let Some(display_locale) = &self.display_locale
                && let Ok(name) = crate::locale::locale_name(&locale, display_locale)
            {
                return Some(name);
            }
            return crate::locale_english_name(&locale).ok();
        }
        if let Some(locale) = self.locale_index
            && let Some(label) = LABELS.iter().find_map(|catalog| catalog.find(id, locale))
        {
            return Some(label.to_owned());
        }
        if let Some(label) = catalog_english_name(id) {
            return Some(label.to_owned());
        }
        static ENGLISH: OnceLock<FluentBundle<FluentResource>> = OnceLock::new();
        message(
            ENGLISH.get_or_init(|| bundle(langid!("en"), ENGLISH_RESOURCES)),
            id,
        )
        .or_else(|| key.fallback().map(str::to_owned))
    }
}

macro_rules! metadata_message {
    ($kind:path, $category:literal, {$($variant:ident => $label:literal),+ $(,)?}) => {
        impl es_fluent::FluentMessage for $kind {
            fn to_fluent_string_with(&self, lookup: &mut es_fluent::FluentMessageLookup<'_>) -> String {
                use es_fluent::registry::{StaticFluentMessageKey, __macro::{static_domain, static_entry_id}};
                let (id, label) = match self {
                    $(Self::$variant => (static_entry_id(concat!("iso-meta-", $category, "-", stringify!($variant))), $label),)+
                };
                let owner = static_domain("iso-types");
                lookup(StaticFluentMessageKey::with_fallback(owner, owner, id, label), None)
            }
        }
    };
}
#[cfg(any(
    feature = "3166-2",
    feature = "language-relations",
    feature = "numbering-systems",
    feature = "regions",
    feature = "units",
))]
pub(crate) use metadata_message;

metadata_message!(crate::LabelSource, "label-source", {
    Icu4x => "ICU4X",
    Fluent => "Fluent",
    Cldr => "CLDR",
    LibraryOfCongress => "Library of Congress",
    Unece => "UNECE",
});

#[cfg(feature = "regional-preferences")]
metadata_message!(crate::PaperSize, "paper-size", {
    A4 => "A4",
    UsLetter => "US-Letter",
});

#[cfg(feature = "13616")]
metadata_message!(crate::BbanCharacterKind, "bban-character-kind", {
    Numeric => "Numeric",
    Alphabetic => "Alphabetic",
    Alphanumeric => "Alphanumeric",
});

#[cfg(feature = "10383")]
metadata_message!(crate::MicKind, "mic-kind", {
    Operating => "Operating",
    Segment => "Segment",
});

#[cfg(feature = "10383")]
metadata_message!(crate::MicStatus, "mic-status", {
    Active => "Active",
    Expired => "Expired",
    Updated => "Updated",
});

/// Keep the catalog and locale label module linked in optimized applications.
#[inline(never)]
pub fn force_link() -> usize {
    let module: &'static dyn I18nModuleRegistration = &MODULE;
    usize::from(!module.data().owner.as_str().is_empty())
}
/// Marker used to verify optimized WASM demo artifacts.
pub const WASM_FORCE_LINK_MARKER: &str = "iso-types-wasm-force-link";
#[cfg(target_arch = "wasm32")]
#[used]
static FORCE_LINK: fn() -> usize = force_link;
#[cfg(target_arch = "wasm32")]
#[used]
static MARKER: [u8; WASM_FORCE_LINK_MARKER.len()] = *b"iso-types-wasm-force-link";
