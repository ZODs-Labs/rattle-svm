//! Refuses a tracked file in a folder that has no layer, and an import that the dependency table of
//! `docs/ARCHITECTURE.md` does not allow.
//!
//! The table's rows match by the longest folder that holds a path; a file at the root needs no row.

mod table;

use std::collections::BTreeSet;

use check::{CannotRun, Finding, Location};

use table::Layers;

/// The name this check reports under.
pub const CHECK: &str = "check-layers";

/// The file that holds the dependency table.
pub const ARCHITECTURE: &str = "docs/ARCHITECTURE.md";

/// A tracked file as check-layers sees it: its path, and its text if [`needs_text`] says so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tracked {
    /// The path from the repository's root.
    pub path: String,
    /// The text, for the files the check parses.
    pub text: Option<String>,
}

/// Whether check-layers reads the text of the tracked file at `path`.
#[must_use]
pub fn needs_text(path: &str) -> bool {
    path == ARCHITECTURE
}

/// The findings on the tracked files.
///
/// # Errors
/// When `docs/ARCHITECTURE.md` is not tracked or its table cannot be read.
pub fn judge(files: &[Tracked]) -> Result<Vec<Finding>, CannotRun> {
    let layers = read_layers(files)?;
    Ok(judge_folders(&layers, files))
}

fn read_layers(files: &[Tracked]) -> Result<Layers, CannotRun> {
    let text = files
        .iter()
        .find(|file| file.path == ARCHITECTURE)
        .and_then(|file| file.text.as_deref())
        .ok_or_else(|| {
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

/// One finding for each folder that holds a tracked file and that no row covers.
fn judge_folders(layers: &Layers, files: &[Tracked]) -> Vec<Finding> {
    let folders: BTreeSet<&str> = files
        .iter()
        .filter_map(|file| parent_folder(&file.path))
        .collect();
    folders
        .into_iter()
        .filter(|folder| layers.row_of(folder).is_none())
        .map(|folder| {
            Finding::refusal(
                Location::file(folder),
                format!("no row of the dependency table in {ARCHITECTURE} covers this folder"),
                "Add a row for it, or move its files into a folder that has one",
            )
        })
        .collect()
}

/// The folder that holds `path`, with its final `/`; None for a file at the root.
fn parent_folder(path: &str) -> Option<&str> {
    path.rfind('/').map(|end| &path[..=end])
}

#[cfg(test)]
mod tests;
