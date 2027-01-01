//! Which columns the spreadsheet has.

use std::collections::HashSet;

use super::{
    ColumnKind, ImportColumn, ImportRecord, ImportReference, NAME_HEADER, reference::profile_label,
};
use crate::{
    fields::{FieldType, RecordField, RecordFields, RequiredFrom},
    lists::ListKey,
    locations::LocationStatus,
};

/// Every column, in the order of the template.
#[derive(Debug, Clone)]
pub struct ImportColumns(Vec<ImportColumn>);

impl ImportColumns {
    /// Lists the columns: the basics of a location and a link, followed by the
    /// details that the field settings show.
    pub fn new(reference: &ImportReference) -> Self {
        let mut columns = location_basics(reference);
        columns.extend(details(ImportRecord::Location, &reference.location_fields));
        columns.extend(link_basics(reference));
        columns.extend(details(ImportRecord::Link, &reference.link_fields));
        make_headers_unique(&mut columns);
        Self(columns)
    }

    /// Every column.
    pub fn iter(&self) -> impl Iterator<Item = &ImportColumn> {
        self.0.iter()
    }

    /// Finds a column by its header, ignoring capitals and extra spaces.
    pub(super) fn by_header(&self, header: &str) -> Option<&ImportColumn> {
        let wanted = normalised(header);
        self.iter()
            .find(|column| normalised(&column.header) == wanted)
    }

    /// The header of a value, for messages.
    pub(super) fn header_of(&self, record: ImportRecord, key: &str) -> &str {
        self.iter()
            .find(|column| column.record == record && column.key == key)
            .map_or("", |column| column.header.as_str())
    }
}

/// Column names count as equal if they differ only in capitals or spaces.
fn normalised(header: &str) -> String {
    header
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Makes columns of one record under one heading.
struct Basics {
    record: ImportRecord,
    group: &'static str,
    columns: Vec<ImportColumn>,
}

impl Basics {
    fn new(record: ImportRecord, group: &'static str) -> Self {
        Self {
            record,
            group,
            columns: Vec::new(),
        }
    }

    fn add(mut self, key: &str, header: &str, kind: ColumnKind, options: Vec<String>) -> Self {
        self.columns.push(ImportColumn {
            record: self.record,
            key: key.to_owned(),
            header: header.to_owned(),
            group: self.group.to_owned(),
            kind,
            options,
            is_required: matches!(key, "name" | "isp_id"),
        });
        self
    }

    fn plain(self, key: &str, header: &str, kind: ColumnKind) -> Self {
        self.add(key, header, kind, Vec::new())
    }

    fn choice(self, key: &str, header: &str, options: impl Iterator<Item = String>) -> Self {
        self.add(key, header, ColumnKind::Choice, options.collect())
    }
}

/// What every location has.
fn location_basics(reference: &ImportReference) -> Vec<ImportColumn> {
    let labels = |list| {
        reference
            .offered(list)
            .map(|option| option.label.clone())
            .collect::<Vec<_>>()
            .into_iter()
    };
    let states = reference
        .countries
        .iter()
        .flat_map(|country| &country.regions)
        .map(|region| region.name.clone())
        .collect();
    Basics::new(ImportRecord::Location, "Location")
        .plain("name", NAME_HEADER, ColumnKind::Text)
        .choice("type_id", "Location type", labels(ListKey::LocationType))
        .choice("product_id", "Product", labels(ListKey::Product))
        .choice(
            "status",
            "Location status",
            LocationStatus::ALL
                .map(|status| status.label().to_owned())
                .into_iter(),
        )
        .plain("address", "Address", ColumnKind::Text)
        .plain("city", "City", ColumnKind::Text)
        // Text, because the right states depend on the country of the row.
        .add("region_code", "State", ColumnKind::Text, states)
        .plain("postal_code", "Postal code", ColumnKind::Text)
        .choice(
            "country_code",
            "Country",
            reference
                .countries
                .iter()
                .map(|country| country.name.clone()),
        )
        .plain("latitude", "Latitude", ColumnKind::Number)
        .plain("longitude", "Longitude", ColumnKind::Number)
        .choice(
            "billing_profile_id",
            "Billing profile",
            reference.billing_profiles.iter().map(profile_label),
        )
        .columns
}

/// What every link has.
fn link_basics(reference: &ImportReference) -> Vec<ImportColumn> {
    let labels = |list| {
        reference
            .offered(list)
            .map(|option| option.label.clone())
            .collect::<Vec<_>>()
            .into_iter()
    };
    Basics::new(ImportRecord::Link, "ISP link")
        .choice(
            "isp_id",
            "ISP",
            reference.offered_isps().map(|isp| isp.name.clone()),
        )
        .choice("role_id", "Link role", labels(ListKey::LinkRole))
        .choice(
            "connection_type_id",
            "Connection type",
            labels(ListKey::ConnectionType),
        )
        .plain("circuit_id", "Circuit ID", ColumnKind::Text)
        .plain(
            "download_mbps",
            "Download speed (Mbps)",
            ColumnKind::WholeNumber,
        )
        .plain(
            "upload_mbps",
            "Upload speed (Mbps)",
            ColumnKind::WholeNumber,
        )
        .plain("is_installed", "Already working", ColumnKind::YesNo)
        .plain("live_on", "Live since", ColumnKind::Date)
        .columns
}

/// The details of a record that are shown in forms.
fn details(record: ImportRecord, fields: &RecordFields) -> Vec<ImportColumn> {
    fields
        .groups
        .iter()
        .flat_map(|group| {
            group
                .fields
                .iter()
                .filter(|field| field.rule.is_shown)
                .map(|field| ImportColumn {
                    record,
                    key: field.key.clone(),
                    header: header_of(field),
                    group: group.label.clone(),
                    kind: kind_of(field.field_type),
                    options: field.options.clone(),
                    is_required: field.rule.required_from == Some(RequiredFrom::Start),
                })
        })
        .collect()
}

fn header_of(field: &RecordField) -> String {
    if field.unit.is_empty() {
        field.label.clone()
    } else {
        format!("{} ({})", field.label, field.unit)
    }
}

fn kind_of(field_type: FieldType) -> ColumnKind {
    match field_type {
        FieldType::Text | FieldType::LongText => ColumnKind::Text,
        FieldType::Number => ColumnKind::Number,
        FieldType::Date => ColumnKind::Date,
        FieldType::Choice => ColumnKind::Choice,
        FieldType::YesNo => ColumnKind::YesNo,
    }
}

/// Adds the record, and if need be a number, to a header that is taken.
fn make_headers_unique(columns: &mut [ImportColumn]) {
    let mut taken = HashSet::new();
    for column in columns {
        let record = match column.record {
            ImportRecord::Location => "location",
            ImportRecord::Link => "link",
        };
        let label = column.header.clone();
        let mut count = 1;
        while !taken.insert(normalised(&column.header)) {
            column.header = match count {
                1 => format!("{label} ({record})"),
                _ => format!("{label} ({record} {count})"),
            };
            count += 1;
        }
    }
}
