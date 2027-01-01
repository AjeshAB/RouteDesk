//! Going through the rows one by one.

use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::{ImportPlan, PlacedColumn, PlannedSite};
use crate::{
    shared::DomainError,
    site_imports::{
        Cell, ImportColumns, ImportCounts, ImportPreview, ImportProblem, ImportRecord,
        ImportReference, ImportRow, RowLocation, SheetRow, build_link::build_link,
        build_location::build_location, row_values::RowValues,
    },
};

/// A location that rows have named so far.
struct SiteState {
    planned: PlannedSite,
    /// The row that adds it, with its cells. Empty if it was there before.
    first_row: Option<SheetRow>,
    /// Roles that only one link can have and that are taken.
    role_ids: HashSet<Uuid>,
    /// Circuit IDs in use, in small letters.
    circuit_ids: HashSet<String>,
}

/// What is known after some of the rows.
pub(super) struct Planner<'a> {
    columns: &'a ImportColumns,
    reference: &'a ImportReference,
    sites: Vec<SiteState>,
    /// Place in `sites` by name, in small letters.
    by_name: HashMap<String, usize>,
    rows: Vec<ImportRow>,
    problems: Vec<ImportProblem>,
}

impl<'a> Planner<'a> {
    /// Starts with the locations that are there already.
    pub(super) fn new(columns: &'a ImportColumns, reference: &'a ImportReference) -> Self {
        let sites: Vec<_> = reference
            .sites
            .iter()
            .map(|site| SiteState {
                planned: PlannedSite {
                    existing_id: Some(site.id),
                    location: None,
                    links: Vec::new(),
                },
                first_row: None,
                role_ids: site.role_ids.iter().copied().collect(),
                circuit_ids: site
                    .circuit_ids
                    .iter()
                    .map(|id| id.to_lowercase())
                    .collect(),
            })
            .collect();
        let by_name = reference
            .sites
            .iter()
            .enumerate()
            .map(|(index, site)| (site.name.trim().to_lowercase(), index))
            .collect();
        Self {
            columns,
            reference,
            sites,
            by_name,
            rows: Vec::new(),
            problems: Vec::new(),
        }
    }

    /// Adds what one row holds.
    pub(super) fn add_row(&mut self, row: &SheetRow, known: &[PlacedColumn]) {
        let problems_before = self.problems.len();
        let mut location = self.read(row, known, ImportRecord::Location);
        let link = self.read(row, known, ImportRecord::Link);
        let has_link = has_values(row, known, ImportRecord::Link);
        // A cell that cannot be read is reported already. Checking the record
        // without it could only add misleading messages.
        let is_location_readable = !self.has_problem_in(problems_before, ImportRecord::Location);
        let is_link_readable = !self.has_problem_in(problems_before, ImportRecord::Link);

        let Some(name) = location.text("name") else {
            if is_location_readable {
                self.report(
                    row,
                    ImportRecord::Location,
                    "name",
                    "Fill in the location name.",
                );
            }
            return;
        };
        let (index, origin) = match self.by_name.get(&name.to_lowercase()) {
            Some(&index) => {
                let origin = self.repeat_site(index, row, known, has_link);
                (index, origin)
            }
            None => {
                let input = if is_location_readable {
                    let built = build_location(location, name.clone(), self.reference);
                    self.accept(row, ImportRecord::Location, built)
                } else {
                    None
                };
                self.by_name.insert(name.to_lowercase(), self.sites.len());
                self.sites.push(SiteState {
                    planned: PlannedSite {
                        existing_id: None,
                        location: input,
                        links: Vec::new(),
                    },
                    first_row: Some(row.clone()),
                    role_ids: HashSet::new(),
                    circuit_ids: HashSet::new(),
                });
                (self.sites.len() - 1, RowLocation::New)
            }
        };
        let link = if has_link && is_link_readable {
            self.add_link(index, row, link)
        } else {
            None
        };
        if self.problems.len() == problems_before {
            self.rows.push(ImportRow {
                row: row.number,
                location_name: name,
                location: origin,
                link,
            });
        }
    }

    /// Returns the plan.
    pub(super) fn finish(self, ignored_columns: Vec<String>) -> ImportPlan {
        let sites: Vec<_> = self
            .sites
            .into_iter()
            .map(|site| site.planned)
            .filter(|site| site.location.is_some() || !site.links.is_empty())
            .collect();
        let counts = ImportCounts {
            locations: sites.iter().filter(|site| site.location.is_some()).count(),
            links: sites.iter().map(|site| site.links.len()).sum(),
        };
        ImportPlan {
            sites,
            preview: ImportPreview::new(counts, self.rows, self.problems, ignored_columns),
        }
    }

    /// Checks a row whose location is known already: it has to add a link, and
    /// must not say something else about the location.
    fn repeat_site(
        &mut self,
        index: usize,
        row: &SheetRow,
        known: &[PlacedColumn],
        has_link: bool,
    ) -> RowLocation {
        let Some(first) = self.sites[index].first_row.clone() else {
            if !has_link {
                let message = "This location is in the project already. \
                               Fill in an ISP to add a link to it, or remove the row.";
                self.report(row, ImportRecord::Location, "name", message);
            }
            return RowLocation::Existing;
        };
        if !has_link {
            let message = format!(
                "This location is in row {} already. \
                 Fill in an ISP to add another link, or remove the row.",
                first.number
            );
            self.report(row, ImportRecord::Location, "name", message);
        }
        for (index, column) in known {
            if column.record != ImportRecord::Location || column.key == "name" {
                continue;
            }
            let cell = cell_at(row, *index);
            if !cell.is_empty() && cell != cell_at(&first, *index) {
                let message = format!(
                    "This differs from row {}. Describe a location once, in its first row.",
                    first.number
                );
                self.report(row, ImportRecord::Location, &column.key, message);
            }
        }
        RowLocation::SameFile
    }

    /// Adds a link to a location. Returns what to call it, unless it has
    /// mistakes.
    fn add_link(&mut self, index: usize, row: &SheetRow, values: RowValues) -> Option<String> {
        let built = build_link(values, self.reference);
        let (link, role) = self.accept(row, ImportRecord::Link, built)?;
        if let Some(role) = role.filter(|role| role.is_single)
            && !self.sites[index].role_ids.insert(role.id)
        {
            let message = format!(
                "This location has another link with the role {}. Choose a different role.",
                role.label
            );
            self.report(row, ImportRecord::Link, "role_id", message);
            return None;
        }
        // Guards against importing the same file twice.
        if let Some(circuit) = &link.link.circuit_id
            && !self.sites[index].circuit_ids.insert(circuit.to_lowercase())
        {
            let message = "This location has another link with this circuit ID.";
            self.report(row, ImportRecord::Link, "circuit_id", message);
            return None;
        }
        let label = link.label.clone();
        self.sites[index].planned.links.push(link);
        Some(label)
    }

    /// Reads the cells of one record and reports those that do not fit.
    fn read(&mut self, row: &SheetRow, known: &[PlacedColumn], record: ImportRecord) -> RowValues {
        let mut values = RowValues::default();
        for (index, column) in known.iter().filter(|(_, column)| column.record == record) {
            match column.read(cell_at(row, *index)) {
                Ok(Some(value)) => values.insert(&column.key, value),
                Ok(None) => {}
                Err(message) => self.report(row, record, &column.key, message),
            }
        }
        values
    }

    /// Returns a record that passed its checks, or reports what is wrong.
    fn accept<T>(
        &mut self,
        row: &SheetRow,
        record: ImportRecord,
        built: Result<T, DomainError>,
    ) -> Option<T> {
        match built {
            Ok(built) => Some(built),
            Err(DomainError::Validation(fields)) => {
                for (key, message) in fields {
                    self.report(row, record, &key, message);
                }
                None
            }
            Err(error) => {
                self.report(row, record, "", error.to_string());
                None
            }
        }
    }

    fn report(
        &mut self,
        row: &SheetRow,
        record: ImportRecord,
        key: &str,
        message: impl Into<String>,
    ) {
        self.problems.push(ImportProblem {
            row: row.number,
            column: self.columns.header_of(record, key).to_owned(),
            message: message.into(),
        });
    }

    /// Whether a problem since `start` is about this kind of record.
    fn has_problem_in(&self, start: usize, record: ImportRecord) -> bool {
        self.problems[start..].iter().any(|problem| {
            self.columns
                .by_header(&problem.column)
                .is_some_and(|column| column.record == record)
        })
    }
}

/// The cell in a column. Rows end at their last filled cell.
fn cell_at(row: &SheetRow, index: usize) -> &Cell {
    row.cells.get(index).unwrap_or(&Cell::Empty)
}

/// Whether a row says anything about this kind of record.
fn has_values(row: &SheetRow, known: &[PlacedColumn], record: ImportRecord) -> bool {
    known
        .iter()
        .any(|(index, column)| column.record == record && !cell_at(row, *index).is_empty())
}
