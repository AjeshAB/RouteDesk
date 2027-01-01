//! Tests of a whole plan.

use serde_json::json;
use uuid::Uuid;

use super::*;
use crate::{
    fields::{Details, RecordFields, RecordKind},
    isps::Isp,
    lists::{ListKey, ListOption},
    locations::LocationStatus,
    places::{Country, Region},
    site_imports::{Cell, ExistingSite, ImportProblem, RowLocation, SheetRow},
};

const PRIMARY: Uuid = Uuid::from_u128(1);
const KOCHI: Uuid = Uuid::from_u128(2);

/// A project that has Kochi with a primary link already.
fn reference() -> ImportReference {
    ImportReference {
        today: "2027-01-31".parse().unwrap(),
        countries: vec![Country {
            code: "IN".to_owned(),
            name: "India".to_owned(),
            currency: "INR".to_owned(),
            tax_number_label: "GST number".to_owned(),
            tax_number_pattern: None,
            time_zone: "Asia/Kolkata".to_owned(),
            fiscal_year_start_month: 4,
            regions: vec![Region {
                code: "KL".to_owned(),
                name: "Kerala".to_owned(),
                tax_prefix: None,
                is_territory: false,
            }],
        }],
        options: vec![ListOption {
            id: PRIMARY,
            list: ListKey::LinkRole,
            label: "Primary".to_owned(),
            position: 1,
            is_active: true,
            meaning: None,
            is_single: true,
        }],
        isps: vec![Isp {
            id: Uuid::from_u128(3),
            name: "Jio".to_owned(),
            is_active: true,
            details: Details::default(),
            link_count: 0,
        }],
        billing_profiles: Vec::new(),
        location_fields: RecordFields::new(RecordKind::Location, &[], &[]),
        link_fields: RecordFields::new(RecordKind::Link, &[], &[]),
        sites: vec![ExistingSite {
            id: KOCHI,
            name: "Kochi".to_owned(),
            role_ids: vec![PRIMARY],
            circuit_ids: vec!["J-1".to_owned()],
        }],
    }
}

/// A sheet of texts. The first row below the headers is row 2.
fn sheet(headers: &[&str], rows: &[&[&str]]) -> Sheet {
    Sheet {
        headers: headers.iter().map(ToString::to_string).collect(),
        rows: rows
            .iter()
            .zip(2..)
            .map(|(cells, number)| SheetRow {
                number,
                cells: cells.iter().map(|cell| Cell::text(cell)).collect(),
            })
            .collect(),
    }
}

fn plan(headers: &[&str], rows: &[&[&str]]) -> ImportPlan {
    plan_import(&sheet(headers, rows), &reference()).unwrap()
}

/// Where the problems are.
fn places(problems: &[ImportProblem]) -> Vec<(u32, &str)> {
    problems
        .iter()
        .map(|problem| (problem.row, problem.column.as_str()))
        .collect()
}

#[test]
fn rows_with_the_same_name_share_a_location() {
    let plan = plan(
        &[
            "location  NAME",
            "State",
            "ISP",
            "Link role",
            "Live since",
            "Plan name",
            "Floor",
        ],
        &[
            &[
                "Aluva",
                "kerala",
                "jio",
                "Primary",
                "01/12/2026",
                "Gold",
                "2",
            ],
            &["ALUVA", "", "Jio"],
            &["Kochi", "", "Jio"],
            &["Munnar"],
        ],
    );
    assert_eq!(plan.preview.problems, []);
    assert_eq!(plan.preview.counts.locations, 2);
    assert_eq!(plan.preview.counts.links, 3);
    let origins: Vec<_> = plan.preview.rows.iter().map(|row| row.location).collect();
    assert_eq!(
        origins,
        [
            RowLocation::New,
            RowLocation::SameFile,
            RowLocation::Existing,
            RowLocation::New
        ]
    );
    assert_eq!(plan.preview.rows[0].link.as_deref(), Some("Jio (Primary)"));

    let kochi = &plan.sites[0];
    assert_eq!((kochi.existing_id, kochi.links.len()), (Some(KOCHI), 1));
    let aluva = &plan.sites[1];
    let location = aluva.location.as_ref().unwrap();
    assert_eq!(location.region_code.as_deref(), Some("KL"));
    assert_eq!(location.country_code, "IN");
    assert_eq!(location.status, LocationStatus::Active);
    assert_eq!(
        serde_json::to_value(&location.details).unwrap(),
        json!({ "floor": "2" })
    );
    // A day on which it went live says that it works.
    assert!(aluva.links[0].is_installed);
    assert!(!aluva.links[1].is_installed);
    assert_eq!(
        serde_json::to_value(&aluva.links[0].link.details).unwrap(),
        json!({ "plan_name": "Gold" })
    );
}

#[test]
fn every_mistake_is_listed_with_its_place() {
    let plan = plan(
        &[
            "Location name",
            "State",
            "City",
            "ISP",
            "Link role",
            "Circuit ID",
            "Already working",
            "Live since",
        ],
        &[
            &["", "", "Kochi"],
            &["A", "Goa"],
            &["B", "", "Kochi", "Vodafone"],
            &["B", "", "Thrissur", "Jio"],
            &["C", "", "", "", "Primary"],
            &["D", "", "", "Jio", "Primary"],
            &["D", "", "", "Jio", "Primary"],
            &["D"],
            &["Kochi", "", "", "Jio", "Primary"],
            &["Kochi", "", "", "Jio", "", "j-1"],
            &["Kochi"],
            &["E", "", "", "Jio", "", "", "", "01/02/2027"],
            &["F", "", "", "Jio", "", "", "No", "01/12/2026"],
        ],
    );
    assert_eq!(
        places(&plan.preview.problems),
        [
            (2, "Location name"),
            (3, "State"),
            (4, "ISP"),
            (5, "City"),
            (6, "ISP"),
            (8, "Link role"),
            (9, "Location name"),
            (10, "Link role"),
            (11, "Circuit ID"),
            (12, "Location name"),
            (13, "Live since"),
            (14, "Live since"),
        ]
    );
    assert_eq!(plan.preview.problem_count, 12);
}

#[test]
fn unknown_columns_are_named_and_blank_rows_skipped() {
    let plan = plan(
        &["Location name", "Wi-Fi password", ""],
        &[&["A", "x"], &["", "only here"], &[]],
    );
    assert_eq!(plan.preview.ignored_columns, ["Wi-Fi password"]);
    assert_eq!(plan.preview.counts.locations, 1);
    assert_eq!(plan.preview.problems, []);
}

#[test]
fn files_that_make_no_sense_are_refused() {
    let many: Vec<String> = (0..=MAX_ROWS)
        .map(|number| format!("Site {number}"))
        .collect();
    let many: Vec<[&str; 1]> = many.iter().map(|name| [name.as_str()]).collect();
    let many: Vec<&[&str]> = many.iter().map(<[&str; 1]>::as_slice).collect();
    for (headers, rows) in [
        (&["City"][..], &[&["Kochi"][..]][..]),
        (&["Location name"], &[]),
        (&["Location name", "City", "city"], &[&["A"]]),
        (&["Location name"], &many),
    ] {
        let error = plan_import(&sheet(headers, rows), &reference()).unwrap_err();
        assert!(matches!(error, DomainError::Validation(_)), "{headers:?}");
    }
}

#[test]
fn details_with_the_same_name_get_different_headers() {
    let columns = ImportColumns::new(&reference());
    let mut headers: Vec<_> = columns.iter().map(|column| column.header.clone()).collect();
    let count = headers.len();
    headers.sort();
    headers.dedup();
    assert_eq!(headers.len(), count);
}
