//! Refuses a tracked file in a folder that has no layer, and an import that the dependency table of
//! `docs/ARCHITECTURE.md` does not allow.
//!
//! The table's rows match by the longest folder that holds a path; a file at the root needs no row.
//! Imports are the paths a Cargo manifest names as code: path dependencies, patches, replacements,
//! workspace members and the sources of build targets. A path that climbs above the root leads
//! outside the repository and is not judged; an absolute path is refused.

mod cargo;
mod imports;
mod paths;
mod table;
mod toml;

use std::collections::BTreeSet;

use check::{CannotRun, Finding, Location};

use imports::{Import, judge_import, unjudged_imports};
use paths::{file_name, folder_of};
use table::Layers;

/// The name this check reports under.
pub const CHECK: &str = "check-layers";

/// The file that holds the dependency table.
pub const ARCHITECTURE: &str = "docs/ARCHITECTURE.md";

/// The name of a Cargo manifest.
const CARGO_MANIFEST: &str = "Cargo.toml";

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
    path == ARCHITECTURE || file_name(path) == CARGO_MANIFEST
}

/// The findings on the tracked files.
///
/// # Errors
/// When `docs/ARCHITECTURE.md` is not tracked, or its table or a manifest cannot be read.
pub fn judge(files: &[Tracked]) -> Result<Vec<Finding>, CannotRun> {
    let layers = read_layers(files)?;
    let mut findings = judge_folders(&layers, files);
    for manifest in files
        .iter()
        .filter(|file| file_name(&file.path) == CARGO_MANIFEST)
    {
        findings.extend(judge_manifest(&layers, manifest)?);
    }
    Ok(findings)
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

/// The findings on the paths a Cargo manifest imports from its own folder.
fn judge_manifest(layers: &Layers, manifest: &Tracked) -> Result<Vec<Finding>, CannotRun> {
    let text = manifest.text.as_deref().unwrap_or_default();
    let entries = toml::read_strings(text).map_err(|error| {
        CannotRun::new(
            format!(
                "{}:{}: the manifest cannot be read: {}",
                manifest.path, error.line, error.problem
            ),
            "Fix it; check-layers reads the part of TOML that Cargo manifests use",
        )
    })?;
    let paths = cargo::imported_paths(&entries);
    let base = folder_of(&manifest.path);
    let Some(importer) = layers.row_of(base) else {
        return Ok(paths
            .first()
            .map(|_| unjudged_imports(&manifest.path))
            .into_iter()
            .collect());
    };
    let findings = paths.into_iter().filter_map(|entry| {
        let import = Import {
            file: &manifest.path,
            line: entry.line,
            base,
            written: cargo::judged_part(entry),
        };
        judge_import(layers, &import, importer)
    });
    Ok(findings.collect())
}

/// The folder that holds `path`, with its final `/`; None for a file at the root.
fn parent_folder(path: &str) -> Option<&str> {
    path.rfind('/').map(|end| &path[..=end])
}

#[cfg(test)]
mod tests;
