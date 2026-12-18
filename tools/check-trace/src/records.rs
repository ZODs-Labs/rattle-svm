//! The four assurance records, each read from its table into typed rows.

use check::ids::{Id, IdKind, ListError, parse_list};
use check::{Finding, LineNumber, Location};

use crate::tables::{Row, read_rows};

/// Where each record lives, from the repository's root.
pub const REQUIREMENTS_PATH: &str = "docs/assurance/REQUIREMENTS.md";
/// Where the hazards live.
pub const HAZARDS_PATH: &str = "docs/assurance/HAZARDS.md";
/// Where the nonconformances live.
pub const NONCONFORMANCES_PATH: &str = "docs/assurance/NONCONFORMANCES.md";
/// Where the deviations live.
pub const DEVIATIONS_PATH: &str = "docs/assurance/DEVIATIONS.md";

const REQUIREMENT_COLUMNS: [&str; 6] = ["ID", "Requirement", "Parent", "Hazard", "Tier", "Method"];
const HAZARD_COLUMNS: [&str; 4] = ["ID", "Hazard", "Cause", "Control"];
const NONCONFORMANCE_COLUMNS: [&str; 6] = [
    "ID",
    "Fault",
    "Cause",
    "Should have been caught by",
    "Guard added",
    "Requirement",
];
const DEVIATION_COLUMNS: [&str; 5] = ["ID", "Rule", "Why", "Accepted by", "Until"];

const TIERS: [&str; 4] = ["T0", "T1", "T2", "T3"];
const METHODS: [&str; 4] = ["Proof", "Test", "Analysis", "Inspection"];

/// The cell that stands for no ID.
pub const NONE: &str = "—";

/// A row of `REQUIREMENTS.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    /// Its ID.
    pub id: Id,
    /// Its sentence.
    pub sentence: String,
    /// Its parent, if it has one.
    pub parent: Option<Id>,
    /// The hazards it controls.
    pub hazards: Vec<Id>,
    /// Its row's line.
    pub line: LineNumber,
}

/// A row of `HAZARDS.md`, of `NONCONFORMANCES.md` or of `DEVIATIONS.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its ID.
    pub id: Id,
    /// Its second column: the hazard, the fault, or the rule.
    pub sentence: String,
    /// The requirements it names, for a nonconformance; none otherwise.
    pub requirements: Vec<Id>,
    /// Its row's line.
    pub line: LineNumber,
}

/// Every row of one record that reads, and a finding for every one that does not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read<T> {
    /// The rows that read.
    pub rows: Vec<T>,
    /// What is wrong with the rest.
    pub findings: Vec<Finding>,
}

/// Reads `REQUIREMENTS.md`.
#[must_use]
pub fn read_requirements(text: &str) -> Read<Requirement> {
    let (rows, mut findings) = read_rows(REQUIREMENTS_PATH, text, &REQUIREMENT_COLUMNS);
    let mut read = Vec::new();
    for row in &rows {
        let mut cells = Cells::new(REQUIREMENTS_PATH, row);
        let id = cells.id(0, IdKind::Requirement);
        let sentence = cells.text(1);
        if !sentence.starts_with("Withdrawn:") && !sentence.contains("shall") {
            cells.refuse(
                "the requirement has no \"shall\"",
                "State it as one testable sentence with \"shall\"",
            );
        }
        let parent = cells.optional_id(2, IdKind::Requirement);
        let hazards = cells.ids(3, IdKind::Hazard);
        cells.one_of(4, &TIERS);
        cells.words(5, &METHODS);
        findings.append(&mut cells.findings);
        read.extend(id.map(|id| Requirement {
            id,
            sentence: sentence.to_owned(),
            parent,
            hazards,
            line: row.line,
        }));
    }
    Read {
        rows: read,
        findings,
    }
}

/// Reads `HAZARDS.md`.
#[must_use]
pub fn read_hazards(text: &str) -> Read<Entry> {
    read_entries(HAZARDS_PATH, text, &HAZARD_COLUMNS, IdKind::Hazard)
}

/// Reads `NONCONFORMANCES.md`.
#[must_use]
pub fn read_nonconformances(text: &str) -> Read<Entry> {
    read_entries(
        NONCONFORMANCES_PATH,
        text,
        &NONCONFORMANCE_COLUMNS,
        IdKind::Nonconformance,
    )
}

/// Reads `DEVIATIONS.md`.
#[must_use]
pub fn read_deviations(text: &str) -> Read<Entry> {
    read_entries(DEVIATIONS_PATH, text, &DEVIATION_COLUMNS, IdKind::Deviation)
}

fn read_entries(path: &str, text: &str, columns: &[&str], kind: IdKind) -> Read<Entry> {
    let (rows, mut findings) = read_rows(path, text, columns);
    let mut read = Vec::new();
    for row in &rows {
        let mut cells = Cells::new(path, row);
        let id = cells.id(0, kind);
        for column in 1..columns.len() {
            cells.text(column);
        }
        let requirements = match kind {
            IdKind::Nonconformance => cells.ids_or_none(columns.len() - 1, IdKind::Requirement),
            IdKind::Requirement | IdKind::Hazard | IdKind::Adr | IdKind::Deviation => Vec::new(),
        };
        findings.append(&mut cells.findings);
        read.extend(id.map(|id| Entry {
            id,
            sentence: row.cells[1].to_owned(),
            requirements,
            line: row.line,
        }));
    }
    Read {
        rows: read,
        findings,
    }
}

/// The cells of one row, read one by one, with a finding for each that breaks its form.
struct Cells<'a> {
    path: &'a str,
    row: &'a Row<'a>,
    findings: Vec<Finding>,
}

impl<'a> Cells<'a> {
    fn new(path: &'a str, row: &'a Row<'a>) -> Self {
        Self {
            path,
            row,
            findings: Vec::new(),
        }
    }

    fn refuse(&mut self, problem: impl Into<String>, remedy: &str) {
        self.findings.push(Finding::refusal(
            Location::line(self.path, self.row.line),
            problem,
            remedy,
        ));
    }

    fn text(&mut self, column: usize) -> &'a str {
        let cell = self.row.cells[column];
        if cell.is_empty() {
            self.refuse(
                format!("cell {} of the row is empty", column + 1),
                "Fill it in",
            );
        }
        cell
    }

    fn id(&mut self, column: usize, kind: IdKind) -> Option<Id> {
        let cell = self.row.cells[column];
        let id = Id::parse(cell, kind);
        if id.is_none() {
            self.refuse(
                format!("`{cell}` is not an ID of the form this record takes"),
                "Write the ID in its exact form",
            );
        }
        id
    }

    fn optional_id(&mut self, column: usize, kind: IdKind) -> Option<Id> {
        if self.row.cells[column] == NONE {
            return None;
        }
        self.id(column, kind)
    }

    fn ids(&mut self, column: usize, kind: IdKind) -> Vec<Id> {
        let cell = self.row.cells[column];
        parse_list(cell, kind).unwrap_or_else(|error| {
            self.refuse(
                describe(cell, &error),
                "Write IDs separated by a comma and a space, each once",
            );
            Vec::new()
        })
    }

    fn ids_or_none(&mut self, column: usize, kind: IdKind) -> Vec<Id> {
        if self.row.cells[column] == NONE {
            return Vec::new();
        }
        self.ids(column, kind)
    }

    fn one_of(&mut self, column: usize, allowed: &[&str]) {
        let cell = self.row.cells[column];
        if !allowed.contains(&cell) {
            self.refuse(
                format!("`{cell}` is not one of {}", allowed.join(", ")),
                "Use one of them",
            );
        }
    }

    fn words(&mut self, column: usize, allowed: &[&str]) {
        let cell = self.row.cells[column];
        let words: Vec<&str> = cell.split(", ").collect();
        let is_valid = words.iter().all(|word| allowed.contains(word))
            && words
                .iter()
                .enumerate()
                .all(|(i, word)| !words[..i].contains(word));
        if !is_valid {
            let problem = format!(
                "`{cell}` is not a list of {}, each once",
                allowed.join(", ")
            );
            self.refuse(problem, "Separate them by a comma and a space");
        }
    }
}

fn describe(cell: &str, error: &ListError) -> String {
    match error {
        ListError::Empty => "the cell names no ID".to_owned(),
        ListError::NotAnId(part) => {
            format!("`{part}` in `{cell}` is not an ID of the form this column takes")
        }
        ListError::Repeated(id) => format!("`{cell}` names {id} twice"),
    }
}

#[cfg(test)]
mod tests;
