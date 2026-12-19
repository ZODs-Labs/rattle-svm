//! The rule for one import: the folder it points into must have a row, and the importer's row must
//! allow that row.

use check::layers::{Layers, Row};
use check::rattle::is_in_checkout;
use check::{Finding, LineNumber, Location};

use crate::paths::{Resolved, resolve};

/// A path that a project file names as code that a folder uses.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Import<'a> {
    /// The project file that names it.
    pub(crate) file: &'a str,
    /// The line it is named on.
    pub(crate) line: LineNumber,
    /// The folder the path is written from, without a final `/`.
    pub(crate) base: &'a str,
    /// The path as written.
    pub(crate) written: &'a str,
}

/// The finding on an import by code in `importer`'s row, if it breaks the rule.
pub(crate) fn judge_import(layers: &Layers, import: &Import, importer: &Row) -> Option<Finding> {
    let location = Location::line(import.file, import.line);
    let written = import.written;
    let target = match resolve(import.base, written) {
        Resolved::Outside => return None,
        Resolved::Absolute => {
            return Some(Finding::refusal(
                location,
                format!("the path {written} is absolute, so it cannot be judged on another clone"),
                "Write it relative to the file that names it",
            ));
        }
        Resolved::Inside(target) => target,
    };
    let Some(row) = layers.row_of(&target) else {
        return Some(Finding::refusal(
            location,
            format!(
                "the path {written} points into {target}/, which no row of the dependency table covers"
            ),
            "Add a row for that folder to docs/ARCHITECTURE.md",
        ));
    };
    (!Layers::allows(importer, row)).then(|| {
        Finding::refusal(
            location,
            format!(
                "{} may not import {}, where the path {written} points",
                importer.folder, row.folder
            ),
            format!(
                "Import only what the row of {} lists under May import",
                importer.folder
            ),
        )
    })
}

/// The finding on a path of an `AnTT` project file, judged for code in `importer`'s row. A path in
/// the pinned Rattle checkout must lie in a part of Rattle that the row names, a path out of the
/// repository is refused, and any other is judged as [`judge_import`] judges it.
pub(crate) fn judge_antt_path(layers: &Layers, import: &Import, importer: &Row) -> Option<Finding> {
    let location = Location::line(import.file, import.line);
    let written = import.written;
    if is_in_checkout(written) {
        return (!Layers::allows_rattle(importer, written)).then(|| {
            Finding::refusal(
                location,
                format!(
                    "{} may import no part of Rattle that holds the path {written}",
                    importer.folder
                ),
                format!(
                    "Import only what the row of {} lists under May import",
                    importer.folder
                ),
            )
        });
    }
    if resolve(import.base, written) == Resolved::Outside {
        return Some(Finding::refusal(
            location,
            format!(
                "the path {written} leads out of the repository, where the toolchain's container puts the Rattle checkout and AnTT's cache"
            ),
            "Write a path that stays in the repository, or a path below /rattle/ for Rattle's files",
        ));
    }
    judge_import(layers, import, importer)
}

/// The finding on a project file whose own folder has no row, so its imports cannot be judged.
pub(crate) fn unjudged_imports(file: &str) -> Finding {
    Finding::refusal(
        Location::file(file),
        "the folder of this file has no row in the dependency table, so its imports cannot be judged",
        "Move it into a folder that has a row",
    )
}
