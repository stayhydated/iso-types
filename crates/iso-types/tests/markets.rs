#![cfg(feature = "10383")]

use iso_types::{
    Iso3166_1 as Country, Iso10383, MarketRecord, MarketRegistry, MarketRegistryError, MicDate,
    MicStatus,
};

const HEADER: &str = "MIC,OPERATING MIC,OPRT/SGMT,MARKET NAME-INSTITUTION DESCRIPTION,ISO COUNTRY CODE (ISO 3166),STATUS,CREATION DATE,LAST UPDATE DATE,LAST VALIDATION DATE,EXPIRY DATE\n";
const ROWS: &str = "AAAA,AAAA,OPRT,Example operating market,US,ACTIVE,20200101,20200101,20200101,\nAAAB,AAAA,SGMT,Example segment,US,ACTIVE,20210101,20210101,20210101,\nAAAC,AAAA,SGMT,Future segment,US,ACTIVE,20261026,20261026,20261026,\nAAAD,AAAA,SGMT,Pending expiry,US,EXPIRED,20210101,20261026,20261026,20261026\nAAAE,AAAA,SGMT,Expired segment,US,EXPIRED,20210101,20260101,20260101,20260101\n";

#[test]
fn dates_codes_and_effective_registry_graphs_preserve_source_status() {
    let as_of: MicDate = "2026-10-15".parse().unwrap();
    assert_eq!(as_of, "20261015".parse().unwrap());
    assert_eq!(as_of.to_string(), "2026-10-15");
    for input in [
        "20260229",
        "2026-13-01",
        "2026-01-00",
        "-026-10-15",
        "2026101",
        "00000101",
    ] {
        assert!(input.parse::<MicDate>().is_err(), "{input}");
    }
    assert!("20240229".parse::<MicDate>().is_ok());
    for input in ["nasd", "ABC", "ABCDE", "A BC", "ÄBCD"] {
        assert!(input.parse::<Iso10383>().is_err(), "{input}");
    }
    let text = format!("{HEADER}{ROWS}");
    let registry = MarketRegistry::from_csv(text.as_bytes(), as_of).unwrap();
    assert_eq!(registry.len(), 3);
    let operating = "AAAA".parse().unwrap();
    assert_eq!(registry.segments(operating).count(), 2);
    assert_eq!(registry.for_country(Country::Us).count(), 3);
    assert_eq!(registry.for_country(Country::Ca).count(), 0);
    assert!(registry.get("AAAC".parse().unwrap()).is_none());
    assert!(registry.get("AAAE".parse().unwrap()).is_none());
    let expiring = registry.get("AAAD".parse().unwrap()).unwrap();
    assert_eq!(expiring.reported_status, MicStatus::Expired);
    assert_eq!(expiring.last_update_date, Some("20261026".parse().unwrap()));
    assert!(expiring.is_active_on(as_of));
    assert!(!expiring.is_active_on("20261026".parse().unwrap()));
}

#[test]
fn quoted_csv_and_diagnostics_use_real_records() {
    let as_of = "20261015".parse().unwrap();
    let quoted = format!(
        "{HEADER}AAAA,AAAA,OPRT,\"Example, \"\"quoted\"\" market\nsecond line\",US,ACTIVE,20200101,,,\n"
    );
    let registry = MarketRegistry::from_csv(quoted.as_bytes(), as_of).unwrap();
    assert_eq!(
        registry.iter().next().unwrap().name(),
        "Example, \"quoted\" market\nsecond line"
    );
    let orphan = format!("{HEADER}AAAB,AAAA,SGMT,Example segment,US,ACTIVE,20200101,,,\n");
    assert!(matches!(
        MarketRegistry::from_csv(orphan.as_bytes(), as_of),
        Err(MarketRegistryError::InvalidOperatingMic { .. })
    ));
    let duplicate = format!("{HEADER}{ROWS}AAAA,AAAA,OPRT,Duplicate,US,ACTIVE,20200101,,,\n");
    assert!(matches!(
        MarketRegistry::from_csv(duplicate.as_bytes(), as_of),
        Err(MarketRegistryError::DuplicateCode(_))
    ));
    assert!(matches!(
        MarketRegistry::from_csv("MIC\nAAAA\n".as_bytes(), as_of),
        Err(MarketRegistryError::MissingColumn(_))
    ));
}

#[test]
fn expiry_before_creation_is_invalid_even_when_the_record_is_filtered_out() {
    let as_of = "20240301".parse().unwrap();
    let text = format!("{HEADER}AAAA,AAAA,OPRT,Example,US,EXPIRED,20240229,,,20240228\n");
    assert!(matches!(
        MarketRegistry::from_csv(text.as_bytes(), as_of),
        Err(MarketRegistryError::InvalidRecord {
            row: 2,
            field: "EXPIRY DATE",
            value,
        }) if value == "20240228"
    ));
}

#[test]
fn cloned_records_preserve_named_fields_regardless_of_column_order() {
    fn record(text: &str) -> MarketRecord {
        let registry =
            MarketRegistry::from_csv(text.as_bytes(), "20240229".parse().unwrap()).unwrap();
        registry.get("AAAA".parse().unwrap()).unwrap().clone()
    }

    let row = "AAAA,AAAA,OPRT,Example,US,UPDATED,2024-02-29,,,";
    let notes = "\"Café, \"\"quoted\"\"\nline 2\"";
    let first = record(&format!("NOTES,{HEADER}{notes},{row}\n"));
    let reordered = format!("{},NOTES\n{row},{notes}\n", HEADER.trim_end());
    let last = record(&reordered);
    assert_eq!(first.name(), "Example");
    assert_eq!(first.field("NOTES"), Some("Café, \"quoted\"\nline 2"));
    assert_eq!(first.field("notes"), None);
    assert_eq!(first.field("EXPIRY DATE"), Some(""));
    assert_eq!(first.field("CREATION DATE"), Some("2024-02-29"));
    assert_eq!(first, last);
    assert_eq!(format!("{first:?}"), format!("{last:?}"));
    assert_ne!(first, record(&reordered.replace("Café", "Other")));
    assert_ne!(first, record(&reordered.replace("2024-02-29", "20240229")));
}

#[test]
fn duplicate_extra_headers_and_filtered_rows_keep_their_diagnostics() {
    let as_of = "20240229".parse().unwrap();
    let import = |text: &str| MarketRegistry::from_csv(text.as_bytes(), as_of);
    assert!(matches!(
        import(&format!("NOTES,NOTES,{HEADER}")),
        Err(MarketRegistryError::DuplicateColumn(column)) if column == "NOTES"
    ));

    let future = "AAAA,AAAA,OPRT,\"Future\nmarket\",US,ACTIVE,20240301,,,\n";
    let active = "AAAA,AAAA,OPRT,Active,US,ACTIVE,20240229,,,\n";
    let excluded = "AAAA,AAAA,OPRT,Excluded,ZZ,ACTIVE,20240229,,,\n";
    for filtered in [future, excluded] {
        assert!(import(&format!("{HEADER}{filtered}")).unwrap().is_empty());
        assert!(matches!(
            import(&format!("{HEADER}{filtered}{active}")),
            Err(MarketRegistryError::DuplicateCode(code)) if code.as_str() == "AAAA"
        ));
    }
    let invalid = "BBBB,BBBB,OPRT,Expired,US,EXPIRED,20200101,,20230229,20240229\n";
    assert!(matches!(
        import(&format!("{HEADER}{future}{invalid}")),
        Err(MarketRegistryError::InvalidRecord {
            row: 3,
            field: "LAST VALIDATION DATE",
            value,
        }) if value == "20230229"
    ));
}

#[test]
fn expiry_removes_the_parent_on_the_segments_creation_date() {
    let parent = "AAAA,AAAA,OPRT,Parent,US,EXPIRED,20200101,,,20240229\n";
    let segment = "BBBB,AAAA,SGMT,Segment,US,ACTIVE,20240229,,,\n";
    let text = format!("{HEADER}{parent}{segment}");
    let import = |day: &str| MarketRegistry::from_csv(text.as_bytes(), day.parse().unwrap());
    assert_eq!(import("20240228").unwrap().len(), 1);
    assert!(matches!(
        import("20240229"),
        Err(MarketRegistryError::InvalidOperatingMic { code, operating_mic })
            if code.as_str() == "BBBB" && operating_mic.as_str() == "AAAA"
    ));
}
