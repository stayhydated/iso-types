//! Extract catalog names and currency formatting metadata from pinned ICU4X providers.
use icu_datetime::provider::names::{
    DatetimeNamesMonthGregorianV1, DatetimeNamesWeekdayV1, MonthNames,
};
use icu_experimental::dimension::provider::currency::extended::CurrencyExtendedDataV1;
use icu_experimental::dimension::provider::currency::fractions::{CurrencyFractionsV1, Rounding};
use icu_locale::{
    Locale, LocaleCanonicalizer, data_locale,
    fallback::LocaleFallbacker,
    locale,
    names::{
        LanguageIdentifierDisplayName, LanguageIdentifierDisplayNameOptions, RegionDisplayName,
        ScriptDisplayName,
    },
};
use icu_plurals::PluralRules;
use icu_provider::prelude::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, error::Error, path::Path};
use writeable::{TryWriteable, Writeable};

fn request<'a>(attributes: &'a str, display_locale: &'a DataLocale) -> DataRequest<'a> {
    let mut metadata = DataRequestMetadata::default();
    metadata.silent = true;
    DataRequest {
        id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
            DataMarkerAttributes::from_str_or_panic(attributes),
            display_locale,
        ),
        metadata,
    }
}

fn name_or_missing<T: std::fmt::Display>(
    result: Result<T, DataError>,
) -> Result<Option<String>, DataError> {
    match result {
        Ok(name) => Ok(Some(name.to_string())),
        Err(error) if error.kind == DataErrorKind::IdentifierNotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn requested<'a>(requests: &'a Value, key: &str) -> Result<Vec<&'a str>, Box<dyn Error>> {
    requests[key]
        .as_array()
        .ok_or_else(|| format!("missing {key} requests"))?
        .iter()
        .map(|code| {
            code.as_str()
                .ok_or_else(|| format!("invalid {key} request").into())
        })
        .collect()
}

fn rounding_increment(rounding: Rounding) -> Result<u8, Box<dyn Error>> {
    match rounding {
        Rounding::R1 => Ok(1),
        Rounding::R5 => Ok(5),
        Rounding::R20 => Ok(20),
        Rounding::R50 => Ok(50),
        _ => Err("unsupported ICU currency rounding increment".into()),
    }
}

type DisplayNames = BTreeMap<String, Option<String>>;

struct ZoneName {
    name: String,
    bcp47: String,
}

fn location_names(
    requests: &Value,
    display: &Locale,
) -> Result<(DisplayNames, BTreeMap<String, ZoneName>), Box<dyn Error>> {
    let mut regions = BTreeMap::new();
    for code in requested(requests, "regions")? {
        let name = name_or_missing(RegionDisplayName::try_new_light(
            display.into(),
            code.parse()?,
        ))?;
        regions.insert(code.to_owned(), name);
    }
    let formatter = icu_datetime::NoCalendarFormatter::try_new(
        display.into(),
        icu_datetime::fieldsets::zone::Location,
    )?;
    let mut zones = BTreeMap::new();
    for code in requested(requests, "time_zones")? {
        let zone = icu_time::TimeZone::from_iana_id(code);
        if zone == icu_time::TimeZone::UNKNOWN {
            return Err(format!("ICU time zone mapping is unavailable: {code}").into());
        }
        let name = formatter
            .format(&zone.without_offset())
            .write_to_string()
            .into_owned();
        zones.insert(
            code.to_owned(),
            ZoneName {
                name,
                bcp47: zone.as_str().to_owned(),
            },
        );
    }
    Ok((regions, zones))
}

struct CatalogNames {
    display: Locale,
    data_locales: Vec<DataLocale>,
    currency_plurals: PluralRules,
}

impl CatalogNames {
    fn new(display: Locale, data_locales: Vec<DataLocale>) -> Result<Self, DataError> {
        let currency_plurals = PluralRules::try_new_cardinal((&display).into())?;
        Ok(Self {
            display,
            data_locales,
            currency_plurals,
        })
    }

    fn get(
        &self,
        standard: &str,
        code: &str,
        canonicalizer: &LocaleCanonicalizer,
    ) -> Result<Option<String>, Box<dyn Error>> {
        let display = &self.display;
        let name = match standard {
            "639-1" | "639-2" | "639-3" => match code.parse::<Locale>() {
                Ok(mut target) => {
                    canonicalizer.canonicalize(&mut target);
                    LanguageIdentifierDisplayName::try_new_heavy(
                        display.into(),
                        target.id,
                        LanguageIdentifierDisplayNameOptions::default(),
                    )?
                    .as_borrowed()
                    .try_write_to_string()
                    .ok()
                    .map(|name| name.into_owned())
                }
                Err(_) if code == "qaa-qtz" => None,
                Err(error) => return Err(error.into()),
            },
            "3166-1" => name_or_missing(RegionDisplayName::try_new_light(
                display.into(),
                code.parse()?,
            ))?,
            "15924" => name_or_missing(ScriptDisplayName::try_new_heavy(
                display.into(),
                code.parse()?,
            ))?,
            "4217" => load_names::<CurrencyExtendedDataV1>(
                &icu_experimental::provider::Baked,
                code,
                &self.data_locales,
            )?
            .map(|payload| {
                payload
                    .get()
                    .get(1_u64.into(), &self.currency_plurals)
                    .to_owned()
            }),
            _ => unreachable!(),
        };
        Ok(name)
    }
}

fn load_names<M: DataMarker>(
    provider: &impl DataProvider<M>,
    attributes: &str,
    display_locales: &[DataLocale],
) -> Result<Option<DataPayload<M>>, DataError> {
    for display in display_locales {
        if let Some(response) = provider
            .load(request(attributes, display))
            .allow_identifier_not_found()?
        {
            return Ok(Some(response.payload));
        }
    }
    Ok(None)
}

fn calendar_names(
    catalogs: &mut BTreeMap<&str, DisplayNames>,
    display_locales: &[DataLocale],
) -> Result<(), Box<dyn Error>> {
    let months = load_names::<DatetimeNamesMonthGregorianV1>(
        &icu_datetime::provider::Baked,
        "5s",
        display_locales,
    )?
    .ok_or("ICU Gregorian month data unavailable")?;
    let MonthNames::Linear(months) = months.get() else {
        return Err("Gregorian months must be linear".into());
    };
    catalogs.insert(
        "8601-month",
        (1..=12)
            .map(|month| {
                Ok((
                    format!("{month:02}"),
                    Some(
                        months
                            .get(month - 1)
                            .ok_or("missing month name")?
                            .to_owned(),
                    ),
                ))
            })
            .collect::<Result<_, Box<dyn Error>>>()?,
    );
    let weekdays = load_names::<DatetimeNamesWeekdayV1>(
        &icu_datetime::provider::Baked,
        "5s",
        display_locales,
    )?
    .ok_or("ICU weekday data unavailable")?;
    catalogs.insert(
        "8601-weekday",
        (1..=7)
            .map(|day| {
                Ok((
                    day.to_string(),
                    Some(
                        weekdays
                            .get()
                            .names
                            .get(day % 7)
                            .ok_or("missing weekday name")?
                            .to_owned(),
                    ),
                ))
            })
            .collect::<Result<_, Box<dyn Error>>>()?,
    );
    Ok(())
}

fn localized_snapshot(requests: &Value) -> Result<Value, Box<dyn Error>> {
    let canonicalizer = LocaleCanonicalizer::new_extended();
    let fallbacker = LocaleFallbacker::new();
    let catalogs = &requests["catalogs"];
    let mut labels = BTreeMap::new();
    for tag in requested(requests, "locales")? {
        let display = tag.parse::<Locale>()?;
        let mut canonical = display.clone();
        canonicalizer.canonicalize(&mut canonical);
        if canonical.to_string() != tag {
            return Err(format!("use ICU canonical locale {canonical} instead of {tag}").into());
        }
        let (regions, time_zones) = location_names(requests, &display)?;
        let mut fallback = fallbacker
            .for_config(Default::default())
            .fallback_for(tag.parse()?);
        let mut display_locales = Vec::new();
        while !fallback.get().is_unknown() {
            display_locales.push(*fallback.get());
            fallback.step();
        }
        let names = CatalogNames::new(display, display_locales)?;
        let mut result = BTreeMap::new();
        for standard in ["639-1", "639-2", "639-3", "3166-1", "15924", "4217"] {
            let rows = requested(catalogs, standard)?
                .into_iter()
                .map(|code| Ok((code.to_owned(), names.get(standard, code, &canonicalizer)?)))
                .collect::<Result<DisplayNames, Box<dyn Error>>>()?;
            result.insert(standard, rows);
        }
        calendar_names(&mut result, &names.data_locales)?;
        result.insert("regions", regions);
        result.insert(
            "time-zones",
            time_zones
                .into_iter()
                .map(|(code, zone)| (code, Some(zone.name)))
                .collect(),
        );
        labels.insert(tag, result);
    }
    Ok(serde_json::to_value(labels)?)
}

fn english_snapshot(requests: &Value) -> Result<Value, Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../");
    let source = root.join("data/iso");
    let english = locale!("en");
    let (regions, time_zones) = location_names(requests, &english)?;
    let canonicalizer = LocaleCanonicalizer::new_extended();
    let fractions = DataProvider::<CurrencyFractionsV1>::load(
        &icu_experimental::provider::Baked,
        DataRequest::default(),
    )?
    .payload;
    let mut currency_fractions = BTreeMap::new();
    let mut catalogs = BTreeMap::new();
    let english_names = CatalogNames::new(english, vec![data_locale!("en")])?;
    for (standard, file, field) in [
        ("639-1", "639-2", "alpha_2"),
        ("639-2", "639-2", "alpha_3"),
        ("639-3", "639-3", "alpha_3"),
        ("3166-1", "3166-1", "alpha_2"),
        ("15924", "15924", "alpha_4"),
        ("4217", "4217", "alpha_3"),
    ] {
        let records: Value =
            serde_json::from_slice(&std::fs::read(source.join(format!("iso_{file}.json")))?)?;
        let mut names = BTreeMap::new();
        for record in records[file].as_array().ok_or("invalid ISO source array")? {
            let Some(code) = record[field].as_str() else {
                continue;
            };
            if standard == "4217" {
                let currency =
                    icu_experimental::dimension::currency::CurrencyType::try_from_str(code)?;
                let info = fractions.get().resolve(currency);
                currency_fractions.insert(code.to_owned(), json!({
                    "digits": info.digits,
                    "cash_digits": info.cash_digits.unwrap_or(info.digits),
                    "rounding": rounding_increment(info.rounding)?,
                    "cash_rounding": rounding_increment(info.cash_rounding.unwrap_or(info.rounding))?,
                }));
            }
            let name = english_names.get(standard, code, &canonicalizer)?;
            names.insert(code.to_owned(), name);
        }
        catalogs.insert(standard, names);
    }
    calendar_names(&mut catalogs, &english_names.data_locales)?;
    let zone_names: BTreeMap<_, _> = time_zones
        .into_iter()
        .map(|(code, zone)| (code, json!({"name": zone.name, "bcp47": zone.bcp47})))
        .collect();
    Ok(json!({
        "source": "https://github.com/unicode-org/icu4x",
        "display_locale": "en",
        "versions": { "icu_locale": "2.4.0", "icu_datetime": "2.4.0", "icu_experimental": "0.7.0", "icu_time": "2.4.0" },
        "catalogs": catalogs,
        "currency_fractions": currency_fractions,
        "regions": regions,
        "time_zones": zone_names,
    }))
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    let extract = match arguments.as_slice() {
        [argument] if argument == "--stdout" => english_snapshot,
        [argument] if argument == "--localized" => localized_snapshot,
        [argument] if argument == "--help" || argument == "-h" => {
            println!(
                "Extract pinned ICU4X catalog names from JSON requests on stdin.\nUsage: iso-types-icu-data [--stdout | --localized]"
            );
            return Ok(());
        }
        _ => return Err("run python3 -m tools.codegen to extract and verify data".into()),
    };
    let requests = serde_json::from_reader(std::io::stdin().lock())?;
    let output = serde_json::to_string_pretty(&extract(&requests)?)?;
    println!("{output}");
    Ok(())
}
