//! The Markdown tables of the assurance records, read row by row with their line numbers.

use check::{Finding, LineNumber, Location};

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

/// Every run of lines that start with `|`, each line split into cells.
fn tables(text: &str) -> Vec<Vec<Row<'_>>> {
    let mut tables: Vec<Vec<Row<'_>>> = Vec::new();
    let mut current: Vec<Row<'_>> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('|') {
            current.push(Row {
                line: LineNumber::at_index(index),
                cells: split_cells(trimmed),
            });
        } else if !current.is_empty() {
            tables.push(std::mem::take(&mut current));
        }
    }
    tables.extend((!current.is_empty()).then_some(current));
    tables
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
