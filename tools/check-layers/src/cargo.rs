//! The paths a Cargo manifest names as code its package or workspace uses.

use crate::toml::Entry;

/// The tables whose entries are dependencies.
const DEPENDENCY_TABLES: [&str; 5] = [
    "dependencies",
    "dev-dependencies",
    "dev_dependencies",
    "build-dependencies",
    "build_dependencies",
];

/// The characters where a workspace member's glob begins.
const GLOB_STARTS: [char; 3] = ['*', '?', '['];

/// The paths in a manifest's strings that name code: path dependencies, patches and replacements,
/// workspace members up to their first glob character, the build script, and the sources of build
/// targets.
pub(crate) fn imported_paths(entries: &[Entry]) -> Vec<&Entry> {
    entries
        .iter()
        .filter(|entry| names_code(&entry.key))
        .collect()
}

/// The part of a written path that check-layers judges: a member's glob is cut off.
pub(crate) fn judged_part(entry: &Entry) -> &str {
    if is_member(&entry.key) {
        let end = entry.text.find(GLOB_STARTS).unwrap_or(entry.text.len());
        &entry.text[..end]
    } else {
        &entry.text
    }
}

fn names_code(key: &[String]) -> bool {
    let key: Vec<&str> = key.iter().map(String::as_str).collect();
    match key.as_slice() {
        [table, _, "path"] | ["target", _, table, _, "path"]
            if DEPENDENCY_TABLES.contains(table) =>
        {
            true
        }
        ["workspace", "members"]
        | ["package", "build"]
        | ["workspace", "dependencies", _, "path"]
        | ["patch", _, _, "path"]
        | ["replace", _, "path"]
        | ["lib" | "bin" | "test" | "example" | "bench", "path"] => true,
        _ => false,
    }
}

fn is_member(key: &[String]) -> bool {
    key.len() == 2 && key[0] == "workspace" && key[1] == "members"
}

#[cfg(test)]
mod tests;
