//! The dependency table of `docs/ARCHITECTURE.md`: each folder's layer and what it may import.

use crate::LineNumber;
use crate::rattle;
use crate::report::CannotRun;
use crate::tracked::{Tracked, text_of};

/// The file that holds the dependency table.
pub const ARCHITECTURE: &str = "docs/ARCHITECTURE.md";

/// The heading the table stands under.
const HEADING: &str = "## The dependency rule";

/// The table's columns, in order.
const COLUMNS: [&str; 3] = ["Folder", "Layer", "May import"];

/// The May import cell of a layer that imports nothing.
const NOTHING: &str = "nothing";

/// How a part of Rattle is written in a May import cell.
const RATTLE_PART: &str = "Rattle ";

/// One row: a folder, ending in `/`, the folders of ours it may import, and the parts of Rattle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The folder, ending in `/`.
    pub folder: String,
    may_import: Vec<String>,
    rattle_parts: Vec<rattle::Part>,
}

/// Every row of the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layers {
    rows: Vec<Row>,
}

/// Why the table could not be read, at which line of `docs/ARCHITECTURE.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TableError {
    line: LineNumber,
    problem: String,
}

/// The dependency table of the tracked [`ARCHITECTURE`].
///
/// # Errors
/// When it is not tracked, or its table cannot be read.
pub fn read_layers(files: &[Tracked]) -> Result<Layers, CannotRun> {
    let text = text_of(files, ARCHITECTURE, || {
        CannotRun::new(
            format!("{ARCHITECTURE} is missing, so there is no dependency table to judge by"),
            "Add it, with the table of Folder, Layer and May import under `## The dependency rule`",
        )
    })?;
    Layers::parse(text).map_err(|error| {
        CannotRun::new(
            format!(
                "{ARCHITECTURE}:{}: the dependency table cannot be read: {}",
                error.line, error.problem
            ),
            "Write it as three columns, Folder, Layer and May import, one row per folder",
        )
    })
}

impl Layers {
    /// Reads the first table under the heading `## The dependency rule`.
    fn parse(text: &str) -> Result<Self, TableError> {
        let lines: Vec<&str> = text.lines().collect();
        let heading = lines
            .iter()
            .position(|line| line.trim_end() == HEADING)
            .ok_or_else(|| error(1, format!("there is no heading `{HEADING}`")))?;
        let start = table_start(&lines, heading)?;
        read_header(&lines, start)?;
        let mut rows: Vec<Row> = Vec::new();
        let body = lines[start + 2..]
            .iter()
            .take_while(|l| l.trim_start().starts_with('|'));
        for (offset, line) in body.enumerate() {
            let number = start + 3 + offset;
            let row = read_row(line, number)?;
            if rows.iter().any(|r| r.folder == row.folder) {
                return Err(error(
                    number,
                    format!("the folder {} has a second row", row.folder),
                ));
            }
            rows.push(row);
        }
        let layers = Self { rows };
        layers.check_imports_name_rows(start)?;
        Ok(layers)
    }

    /// The row of the longest folder that holds `path`, a file or folder path from the root.
    #[must_use]
    pub fn row_of(&self, path: &str) -> Option<&Row> {
        let path = if path.ends_with('/') {
            path.to_owned()
        } else {
            format!("{path}/")
        };
        self.rows
            .iter()
            .filter(|row| path.starts_with(&row.folder))
            .max_by_key(|row| row.folder.len())
    }

    /// Whether code of `importer`'s layer may import code of `target`'s layer: only its own, or one
    /// its row names. A row inside another's folder is a layer of its own, named or refused like any other.
    #[must_use]
    pub fn allows(importer: &Row, target: &Row) -> bool {
        importer.folder == target.folder || importer.may_import.contains(&target.folder)
    }

    /// Whether code of `importer`'s layer may read the files at `path` in the pinned Rattle
    /// checkout: only when its row names a part of Rattle that holds them.
    #[must_use]
    pub fn allows_rattle(importer: &Row, path: &str) -> bool {
        importer.rattle_parts.iter().any(|part| part.holds(path))
    }

    fn check_imports_name_rows(&self, start: usize) -> Result<(), TableError> {
        for (index, row) in self.rows.iter().enumerate() {
            if let Some(unknown) = row
                .may_import
                .iter()
                .find(|f| !self.rows.iter().any(|r| &r.folder == *f))
            {
                return Err(error(
                    start + 3 + index,
                    format!("{} may import {unknown}, which has no row", row.folder),
                ));
            }
        }
        Ok(())
    }
}

/// The index of the table's header line: the first line after the heading that starts with `|`.
fn table_start(lines: &[&str], heading: usize) -> Result<usize, TableError> {
    for (index, line) in lines.iter().enumerate().skip(heading + 1) {
        if line.trim_start().starts_with('|') {
            return Ok(index);
        }
        if line.starts_with('#') {
            break;
        }
    }
    Err(error(
        heading + 1,
        format!("there is no table under `{HEADING}`"),
    ))
}

fn read_header(lines: &[&str], start: usize) -> Result<(), TableError> {
    let header = cells(lines[start]).filter(|c| c.as_slice() == COLUMNS);
    if header.is_none() {
        return Err(error(
            start + 1,
            "the table's columns are not exactly Folder, Layer, May import".to_owned(),
        ));
    }
    let is_separator = lines
        .get(start + 1)
        .and_then(|line| cells(line))
        .is_some_and(|c| c.len() == COLUMNS.len() && c.iter().all(|cell| is_rule(cell)));
    if is_separator {
        Ok(())
    } else {
        Err(error(
            start + 2,
            "the table's header is not followed by a separator row".to_owned(),
        ))
    }
}

fn read_row(line: &str, number: usize) -> Result<Row, TableError> {
    let row = cells(line).filter(|c| c.len() == COLUMNS.len());
    let Some([folder, layer, may_import]) = row.as_deref() else {
        return Err(error(
            number,
            "the row does not have exactly three cells".to_owned(),
        ));
    };
    let folder = unquote(folder);
    if !is_folder(folder) {
        return Err(error(
            number,
            format!("the folder `{folder}` is not a relative path ending in `/`"),
        ));
    }
    if layer.is_empty() {
        return Err(error(number, format!("the folder {folder} has no layer")));
    }
    let (may_import, rattle_parts) = read_imports(may_import, number)?;
    Ok(Row {
        folder: folder.to_owned(),
        may_import,
        rattle_parts,
    })
}

/// The folders and the parts of Rattle that a May import cell names.
fn read_imports(cell: &str, number: usize) -> Result<(Vec<String>, Vec<rattle::Part>), TableError> {
    let mut folders = Vec::new();
    let mut parts = Vec::new();
    if cell == NOTHING {
        return Ok((folders, parts));
    }
    for item in cell.split(", ").map(unquote) {
        if let Some(name) = item.strip_prefix(RATTLE_PART) {
            parts.push(read_part(item, name, number)?);
            continue;
        }
        if !is_folder(item) {
            return Err(error(
                number,
                format!("`{item}` is neither a folder ending in `/` nor `Rattle <part>`"),
            ));
        }
        folders.push(item.to_owned());
    }
    Ok((folders, parts))
}

fn read_part(item: &str, name: &str, number: usize) -> Result<rattle::Part, TableError> {
    rattle::Part::named(name).ok_or_else(|| {
        let known: Vec<String> = (rattle::Part::ALL.iter())
            .map(|part| format!("{RATTLE_PART}{}", part.name()))
            .collect();
        error(
            number,
            format!(
                "`{item}` names no part of Rattle; the parts are {}",
                known.join(", ")
            ),
        )
    })
}

/// The cells of a table line, or None if it is not one.
fn cells(line: &str) -> Option<Vec<&str>> {
    let inner = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    Some(inner.split('|').map(str::trim).collect())
}

fn unquote(cell: &str) -> &str {
    cell.strip_prefix('`')
        .and_then(|c| c.strip_suffix('`'))
        .unwrap_or(cell)
}

fn is_folder(text: &str) -> bool {
    text.len() > 1
        && text.ends_with('/')
        && !text.starts_with('/')
        && text.split('/').all(|part| part != "." && part != "..")
        && !text.contains("//")
        && !text.contains(char::is_whitespace)
}

fn is_rule(cell: &str) -> bool {
    let dashes = cell.trim_start_matches(':').trim_end_matches(':');
    !dashes.is_empty() && dashes.bytes().all(|b| b == b'-')
}

/// A table error at line `number`, counted from 1 as the reader counts.
fn error(number: usize, problem: String) -> TableError {
    TableError {
        line: LineNumber::at_index(number.saturating_sub(1)),
        problem,
    }
}

#[cfg(test)]
mod tests;
