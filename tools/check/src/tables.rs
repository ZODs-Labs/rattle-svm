//! The Markdown tables of the assurance records, read row by row with their line numbers.

use crate::{Finding, LineNumber, Location};

/// A row of a table: its line in the file and its cells, trimmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row<'a> {
    /// Its line.
    pub line: LineNumber,
    /// Its cells.
    pub cells: Vec<&'a str>,
}

/// The body rows of every table in `text` whose header is exactly `header`, with a finding for
/// every table of another header, every table without a separator row, and every row with the
/// wrong number of cells.
#[must_use]
pub fn read_rows<'a>(path: &str, text: &'a str, header: &[&str]) -> (Vec<Row<'a>>, Vec<Finding>) {
    let mut rows = Vec::new();
    let mut findings = Vec::new();
    for table in tables(text) {
        let Some((head, rest)) = table.split_first() else {
            continue;
        };
        if head.cells != header {
            findings.push(Finding::refusal(
                Location::line(path, head.line),
                format!("the table's header is not `| {} |`", header.join(" | ")),
                "Use the columns the format names, in its order",
            ));
            continue;
        }
        let Some((_, body)) = rest.split_first().filter(|(s, _)| is_separator(s)) else {
            findings.push(Finding::refusal(
                Location::line(path, head.line),
                "the table has no separator row under its header",
                "Add `|---|` cells under the header",
            ));
            continue;
        };
        for row in body {
            if row.cells.len() == header.len() {
                rows.push(row.clone());
            } else {
                findings.push(Finding::refusal(
                    Location::line(path, row.line),
                    format!(
                        "the row has {} cells, not {}",
                        row.cells.len(),
                        header.len()
                    ),
                    "Give every column one cell, and keep `|` out of the text",
                ));
            }
        }
    }
    (rows, findings)
}

/// Every run of lines that start with `|`, each line split into cells. A table shown in a fenced
/// block of code or in an HTML comment is an example, not a record, so those lines are not read.
fn tables(text: &str) -> Vec<Vec<Row<'_>>> {
    let mut tables: Vec<Vec<Row<'_>>> = Vec::new();
    let mut current: Vec<Row<'_>> = Vec::new();
    let mut region = Region::Text;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if region == Region::Text && trimmed.starts_with('|') {
            current.push(Row {
                line: LineNumber::at_index(index),
                cells: split_cells(trimmed),
            });
        } else if !current.is_empty() {
            tables.push(std::mem::take(&mut current));
        }
        region = region.after(trimmed);
    }
    tables.extend((!current.is_empty()).then_some(current));
    tables
}

/// Where a line of Markdown stands: in the text, in a fenced block of code opened by a run of
/// this character, or in an HTML comment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Region {
    Text,
    Fence(char),
    Comment,
}

impl Region {
    /// The region of the next line, given the trimmed text of a line in this one.
    fn after(self, trimmed: &str) -> Self {
        match self {
            Self::Text => match fence_mark(trimmed) {
                Some(mark) => Self::Fence(mark),
                None if opens_comment(trimmed) => Self::Comment,
                None => Self::Text,
            },
            Self::Fence(mark) if fence_mark(trimmed) == Some(mark) => Self::Text,
            Self::Comment if trimmed.contains("-->") => Self::Text,
            Self::Fence(_) | Self::Comment => self,
        }
    }
}

/// The character of the fence that a line opens or closes: three backticks or three tildes.
fn fence_mark(trimmed: &str) -> Option<char> {
    if trimmed.starts_with("```") {
        Some('`')
    } else if trimmed.starts_with("~~~") {
        Some('~')
    } else {
        None
    }
}

/// Whether a line leaves an HTML comment open: its last `<!--` is not closed after it.
fn opens_comment(trimmed: &str) -> bool {
    trimmed
        .rsplit_once("<!--")
        .is_some_and(|(_, rest)| !rest.contains("-->"))
}

fn split_cells(line: &str) -> Vec<&str> {
    let inner = line.strip_prefix('|').unwrap_or(line);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner.split('|').map(str::trim).collect()
}

fn is_separator(row: &Row<'_>) -> bool {
    row.cells.iter().all(|cell| {
        let dashes = cell.trim_start_matches(':').trim_end_matches(':');
        !dashes.is_empty() && dashes.bytes().all(|b| b == b'-')
    })
}

#[cfg(test)]
mod tests;
