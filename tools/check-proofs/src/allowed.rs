//! The lists that allow an unproved statement or a native extension, each entry for one file.

use std::collections::BTreeSet;

use check::{Finding, LineNumber, Location};

/// What one list allows: pairs of a tracked file's path and what it may hold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Allowances {
    entries: BTreeSet<(String, String)>,
}

impl Allowances {
    /// Reads a list kept at `list_path`: one `<path> <entry>` per line; blank lines and lines that
    /// start with `#` are ignored. A malformed line, or one naming a file that is not tracked, is a
    /// finding, and allows nothing.
    pub(crate) fn read(
        list_path: &str,
        text: &str,
        tracked: &BTreeSet<&str>,
    ) -> (Self, Vec<Finding>) {
        let mut allowances = Self::default();
        let mut findings = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let at = Location::line(list_path, LineNumber::at_index(index));
            match line.split_once(' ') {
                Some((path, entry)) if !entry.trim().is_empty() && tracked.contains(path) => {
                    allowances
                        .entries
                        .insert((path.to_owned(), entry.trim().to_owned()));
                }
                Some((path, entry)) if !entry.trim().is_empty() => findings.push(Finding::refusal(
                    at,
                    format!(
                        "the line allows `{}` in {path}, which is not a tracked file",
                        entry.trim()
                    ),
                    "Remove the line, or name the file by its path from the repository's root",
                )),
                _ => findings.push(Finding::refusal(
                    at,
                    "the line is not a path, a space and what the list allows there",
                    "Write it as `<path> <entry>`",
                )),
            }
        }
        (allowances, findings)
    }

    /// Whether the list allows `entry` in the file at `path`.
    pub(crate) fn allows(&self, path: &str, entry: &str) -> bool {
        self.entries.contains(&(path.to_owned(), entry.to_owned()))
    }
}

#[cfg(test)]
mod tests;
