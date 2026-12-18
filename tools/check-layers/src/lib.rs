//! Refuses a tracked file in a folder that has no layer, and an import that the dependency table of
//! `docs/ARCHITECTURE.md` does not allow.
//!
//! The table's rows match by the longest folder that holds a path; a file at the root needs no row.
//! Imports are the paths a Cargo manifest names as code: path dependencies, patches, replacements,
//! workspace members and the sources of build targets. A path that climbs above the root leads
//! outside the repository and is not judged; an absolute path is refused. An `AnTT` project's imports
//! are the paths of its `antt-project.json`, its `src` and its mounts, judged for its own folder and
//! for the folder of each `AnTT` file it holds. Such a path below `/rattle/` names the pinned Rattle
//! checkout, and passes only where the row names a part of Rattle that holds it; one that climbs
//! above the root is refused, since the toolchain's container mounts other folders there.
//!
//! Until check-layers can read their imports, it refuses Rattle and Bazel files, a Rust file in no
//! Cargo package and an `AnTT` file in no project, so that adding one forces it to be extended.

mod antt;
mod cargo;
mod imports;
mod kinds;
mod paths;
mod table;
mod toml;

use std::collections::BTreeSet;

use check::paths::has_extension;
use check::{CannotRun, Finding, Location};

use antt::{PROJECT_FILE, read_paths};
use imports::{Import, judge_antt_path, judge_import, unjudged_imports};
use kinds::unread_kind;
use paths::{file_name, folder_of, is_within};
use table::{Layers, Row};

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
    path == ARCHITECTURE || [CARGO_MANIFEST, PROJECT_FILE].contains(&file_name(path))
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
    findings.extend(judge_antt(&layers, files)?);
    findings.extend(judge_unread_files(files));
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

/// The findings on the paths of `AnTT` projects, and on `AnTT` files that are in no project.
fn judge_antt(layers: &Layers, files: &[Tracked]) -> Result<Vec<Finding>, CannotRun> {
    let projects: Vec<&Tracked> = files
        .iter()
        .filter(|f| file_name(&f.path) == PROJECT_FILE)
        .collect();
    let mut importers: Vec<BTreeSet<&str>> = projects
        .iter()
        .map(|project| BTreeSet::from([folder_of(&project.path)]))
        .collect();
    let mut findings = Vec::new();
    for file in files.iter().filter(|f| has_extension(&f.path, "antt")) {
        match nearest_project(&projects, &file.path) {
            Some(index) => {
                importers[index].insert(folder_of(&file.path));
            }
            None => findings.push(Finding::refusal(
                Location::file(&file.path),
                "this AnTT file is in no project, so check-layers cannot read its imports",
                format!("Add an {PROJECT_FILE} in its folder or a folder above it"),
            )),
        }
    }
    for (project, folders) in projects.iter().zip(&importers) {
        findings.extend(judge_project(layers, project, folders)?);
    }
    Ok(findings)
}

/// The index of the project file nearest above `path`, if any.
fn nearest_project(projects: &[&Tracked], path: &str) -> Option<usize> {
    (projects.iter().enumerate())
        .filter(|(_, project)| is_within(path, folder_of(&project.path)))
        .max_by_key(|(_, project)| project.path.len())
        .map(|(index, _)| index)
}

/// The findings on one project's paths, judged for each folder of code the project holds.
fn judge_project(
    layers: &Layers,
    project: &Tracked,
    folders: &BTreeSet<&str>,
) -> Result<Vec<Finding>, CannotRun> {
    let text = project.text.as_deref().unwrap_or_default();
    let paths = read_paths(text).map_err(|error| {
        CannotRun::new(
            format!(
                "{}:{}: the project file cannot be read: {}",
                project.path, error.line, error.problem
            ),
            "Fix it to a JSON object whose `mounts` maps module names to paths, and whose `src`, if any, is a path",
        )
    })?;
    let base = folder_of(&project.path);
    let mut findings = Vec::new();
    let mut importers: Vec<&Row> = Vec::new();
    for folder in folders.iter().filter(|_| !paths.is_empty()) {
        match layers.row_of(folder) {
            Some(row) if !importers.contains(&row) => importers.push(row),
            Some(_) => {}
            None => findings.extend((*folder == base).then(|| unjudged_imports(&project.path))),
        }
    }
    for importer in importers {
        for path in &paths {
            let import = Import {
                file: &project.path,
                line: path.line,
                base,
                written: &path.written,
            };
            findings.extend(judge_antt_path(layers, &import, importer));
        }
    }
    Ok(findings)
}

/// The findings on Rattle and Bazel files, and on Rust files in no Cargo package.
fn judge_unread_files(files: &[Tracked]) -> Vec<Finding> {
    let packages: Vec<&str> = (files.iter())
        .filter(|file| file_name(&file.path) == CARGO_MANIFEST)
        .map(|file| folder_of(&file.path))
        .collect();
    let refuse = |path: &str, problem: String, remedy: &str| {
        Finding::refusal(Location::file(path), problem, remedy)
    };
    files
        .iter()
        .filter_map(|file| {
            if let Some(kind) = unread_kind(&file.path) {
                let problem = format!("check-layers cannot read the imports of {kind} yet");
                return Some(refuse(&file.path, problem, "Extend check-layers to read them before adding one"));
            }
            let is_outside = has_extension(&file.path, "rs") && !packages.iter().any(|p| is_within(&file.path, p));
            is_outside.then(|| {
                let problem = "this Rust file is in no Cargo package, so check-layers cannot read its imports".to_owned();
                refuse(&file.path, problem, "Move it into a package, or extend check-layers to read the crate that holds it")
            })
        })
        .collect()
}

/// The folder that holds `path`, with its final `/`; None for a file at the root.
fn parent_folder(path: &str) -> Option<&str> {
    path.rfind('/').map(|end| &path[..=end])
}

#[cfg(test)]
mod tests;
