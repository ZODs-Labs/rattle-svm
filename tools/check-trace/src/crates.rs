//! The Rust files a build reaches: the crate roots Cargo finds by default in each package, and every
//! file that a `mod name;` line in a reached file names. A test in any other file never runs.
//!
//! A module declared inside an inline `mod name { … }` block, or moved by a `#[path]` attribute, is
//! not followed, so its file counts as unreached and its tests as evidence of nothing.

use std::collections::BTreeSet;
use std::path::Path;

use crate::judge::Snapshot;

/// Every tracked Rust file that some crate of a tracked Cargo package reaches.
pub(crate) fn reached_rust_files(snapshot: &Snapshot) -> BTreeSet<String> {
    let roots = crate_roots(&snapshot.tracked);
    let mut reached = BTreeSet::new();
    let mut pending: Vec<String> = roots.iter().cloned().collect();
    while let Some(path) = pending.pop() {
        if !reached.insert(path.clone()) {
            continue;
        }
        let Some(text) = snapshot.files.get(&path) else {
            continue;
        };
        let folder = module_folder(&path, roots.contains(&path));
        for name in declared_modules(text) {
            let candidates = [
                format!("{folder}{name}.rs"),
                format!("{folder}{name}/mod.rs"),
            ];
            pending.extend(
                candidates
                    .into_iter()
                    .filter(|c| snapshot.tracked.contains(c)),
            );
        }
    }
    reached
}

/// The files that Cargo builds as crate roots by default, in every folder that holds a Cargo.toml.
fn crate_roots(tracked: &BTreeSet<String>) -> BTreeSet<String> {
    let packages: Vec<&str> = (tracked.iter())
        .filter_map(|path| path.strip_suffix("Cargo.toml"))
        .filter(|folder| folder.is_empty() || folder.ends_with('/'))
        .collect();
    (tracked.iter())
        .filter(|path| {
            (packages.iter()).any(|folder| path.strip_prefix(folder).is_some_and(is_crate_root))
        })
        .cloned()
        .collect()
}

/// Whether a path, from its package's folder, is one of Cargo's default crate roots.
fn is_crate_root(rest: &str) -> bool {
    let parts: Vec<&str> = rest.split('/').collect();
    match parts.as_slice() {
        ["src", "lib.rs" | "main.rs"] | ["build.rs"] | ["src", "bin", _, "main.rs"] => true,
        ["src", "bin", file] | ["tests" | "examples" | "benches", file] => Path::new(file)
            .extension()
            .is_some_and(|extension| extension == "rs"),
        _ => false,
    }
}

/// The folder in which the modules a file declares live: beside a crate root or a `mod.rs`, and in
/// a folder named for the file otherwise.
fn module_folder(path: &str, is_root: bool) -> String {
    let (folder, file) = path.rsplit_once('/').unwrap_or(("", path));
    let folder = if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    };
    if is_root || file == "mod.rs" {
        folder
    } else {
        format!("{folder}{}/", file.trim_end_matches(".rs"))
    }
}

/// The names that `mod name;` lines declare, after any attributes and visibility on the line.
fn declared_modules(text: &str) -> Vec<&str> {
    text.lines().filter_map(declared_module).collect()
}

fn declared_module(line: &str) -> Option<&str> {
    let mut rest = line.trim();
    while let Some(after) = rest.strip_prefix("#[") {
        rest = after.split_once(']')?.1.trim_start();
    }
    if let Some(after) = rest.strip_prefix("pub") {
        rest = after.trim_start();
        if let Some(after) = rest.strip_prefix('(') {
            rest = after.split_once(')')?.1.trim_start();
        }
    }
    let name = rest.strip_prefix("mod ")?.strip_suffix(';')?.trim();
    let is_name = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    is_name.then_some(name)
}

#[cfg(test)]
mod tests;
