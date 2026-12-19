//! Refuses a trusted base that `docs/assurance/TRUSTED.md` does not list. The files of `spec/`,
//! the trusted layer, are believed without proof, so each must be named in a row of that list,
//! beside the reason it is believed: by its own path or by a folder below `spec/` that holds it,
//! in the row's What or Version cell. A row that names `spec/` alone lists none of them, so a
//! passing mention of the layer cannot list the whole of it.
//!
//! Every path of ours that a row names must be a tracked file or a folder that holds one, so that
//! no row vouches for a file that is gone. A path in the Version cell is read as the row's pin, the
//! file that fixes the version the row trusts; whether a pin still holds that version is not read.
//!
//! What a row names is read narrowly: the first word of each code span in its cells, less a
//! leading `./`, when a row of the dependency table in `docs/ARCHITECTURE.md`, read as check-layers
//! reads it, holds that word. A path in plain text, after another word in a code span, as in
//! `RATTLE_DIR=x toolchain/run-antt`, or in the text above the table is not read, and neither is a
//! path of the pinned Rattle, such as `rattle/docs/THREAT_MODEL.md`.
//!
//! What it cannot see: which parts a claim rests on. That a claim rests on an external part, such
//! as `AnTT` or Rattle, is read from the rows, not from the proofs, so a part that a proof uses and
//! no row names is found only by a checker.

mod spans;

use check::layers::{ARCHITECTURE, read_layers};
use check::tables::read_rows;
use check::tracked::{Tracked, text_of};
use check::{CannotRun, Finding, Location};

use spans::{Cell, NamedPath, named_paths};

/// The name this check reports under.
pub const CHECK: &str = "check-trusted";

/// The list of what is believed without proof.
pub const TRUSTED_LIST: &str = "docs/assurance/TRUSTED.md";

/// The trusted layer, whose files are believed and not proved (`docs/ARCHITECTURE.md`, The folders).
pub const TRUSTED_LAYER: &str = "spec/";

/// The columns of the trusted list's table, in order.
const TRUSTED_COLUMNS: [&str; 5] = [
    "What",
    "Version",
    "In use",
    "Why it is believed",
    "What it does not cover",
];

/// Whether check-trusted reads the text of the tracked file at `path`.
#[must_use]
pub fn needs_text(path: &str) -> bool {
    path == TRUSTED_LIST || path == ARCHITECTURE
}

/// The findings on the tracked files.
///
/// # Errors
/// When the trusted list is not tracked, or the dependency table cannot be read.
pub fn judge(files: &[Tracked]) -> Result<Vec<Finding>, CannotRun> {
    let layers = read_layers(files)?;
    let list = text_of(files, TRUSTED_LIST, || {
        CannotRun::new(
            format!("{TRUSTED_LIST} is not tracked"),
            "Restore it from the history, since check-trusted reads it",
        )
    })?;
    let (rows, mut findings) = read_rows(TRUSTED_LIST, list, &TRUSTED_COLUMNS);
    let named: Vec<NamedPath<'_>> = rows
        .iter()
        .flat_map(|row| named_paths(row, &layers))
        .collect();
    findings.extend(unlisted_trusted_files(files, &named));
    findings.extend(untracked_named_paths(files, &named));
    Ok(findings)
}

/// A refusal for each tracked file of the trusted layer that no row names in its What or Version
/// cell, by its path or by a folder below the layer that holds it.
fn unlisted_trusted_files(files: &[Tracked], named: &[NamedPath<'_>]) -> Vec<Finding> {
    let is_listed = |path: &str| {
        named.iter().any(|candidate| {
            candidate.cell.lists_what_is_trusted()
                && is_below_trusted_layer(candidate.path)
                && candidate.names(path)
        })
    };
    files
        .iter()
        .map(|file| file.path.as_str())
        .filter(|&path| path.starts_with(TRUSTED_LAYER) && !is_listed(path))
        .map(|path| {
            Finding::refusal(
                Location::file(path),
                format!(
                    "the file is in {TRUSTED_LAYER}, whose files are believed without proof, and no row of {TRUSTED_LIST} names it, or a folder below {TRUSTED_LAYER} that holds it, in its What or Version cell"
                ),
                format!(
                    "Name it, or a folder below {TRUSTED_LAYER} that holds it, in the What or Version cell of a row that says why it is believed"
                ),
            )
        })
        .collect()
}

/// Whether `path` lies below the trusted layer, rather than naming the layer itself.
fn is_below_trusted_layer(path: &str) -> bool {
    path.strip_prefix(TRUSTED_LAYER)
        .is_some_and(|rest| !rest.trim_end_matches('/').is_empty())
}

/// A refusal for each path of ours that a row names and that is neither a tracked file nor a
/// folder that holds one.
fn untracked_named_paths(files: &[Tracked], named: &[NamedPath<'_>]) -> Vec<Finding> {
    named
        .iter()
        .filter(|named_path| !files.iter().any(|file| named_path.names(&file.path)))
        .map(untracked)
        .collect()
}

fn untracked(named: &NamedPath<'_>) -> Finding {
    let at = Location::line(TRUSTED_LIST, named.line);
    let path = named.path;
    match named.cell {
        Cell::Version => Finding::refusal(
            at,
            format!(
                "the Version cell names `{path}`, which is neither a tracked file nor a folder that holds one, so the version that the row trusts is not pinned"
            ),
            "Name the tracked file that holds the pin",
        ),
        Cell::What | Cell::Other => Finding::refusal(
            at,
            format!(
                "the row names `{path}`, which is neither a tracked file nor a folder that holds one"
            ),
            "Correct the path, or take it out of the row",
        ),
    }
}

#[cfg(test)]
mod tests;
