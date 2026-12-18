//! Refuses, in our tree, what lets a proof stand on something unproved: an entry of an `AnTT`
//! project file's `axioms` or `native-extensions`, an `axiom` declaration, or a hole, each unless a
//! list kept in the repository allows it for that file. `AnTT` accepts an axiom its project allows,
//! so the allowance must be visible in review, beside the reason for it.
//!
//! The lists are `tools/allowed-axioms.txt`, for axioms and holes, and
//! `tools/allowed-native-extensions.txt`. Each line names a tracked file and one entry it may hold.

mod allowed;
mod code;
mod project;

use std::collections::BTreeSet;

use check::paths::has_extension;
use check::{CannotRun, Finding, Location};

use allowed::Allowances;
use project::{Lists, judge_project};

/// The name this check reports under.
pub const CHECK: &str = "check-proofs";

/// The list of axioms and holes that check-proofs allows, each for one file.
pub const AXIOMS_LIST: &str = "tools/allowed-axioms.txt";

/// The list of native extensions that check-proofs allows, each for one project file.
pub const NATIVES_LIST: &str = "tools/allowed-native-extensions.txt";

/// The name of an `AnTT` project file.
const PROJECT_FILE: &str = "antt-project.json";

/// A tracked file as check-proofs sees it: its path, and its text if [`needs_text`] says so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tracked {
    /// The path from the repository's root.
    pub path: String,
    /// The text, for the files the check reads.
    pub text: Option<String>,
}

/// Whether check-proofs reads the text of the tracked file at `path`.
#[must_use]
pub fn needs_text(path: &str) -> bool {
    path == AXIOMS_LIST || path == NATIVES_LIST || is_project(path) || has_extension(path, "antt")
}

/// The findings on the tracked files.
///
/// # Errors
/// When a list is not tracked, or a project file cannot be read.
pub fn judge(files: &[Tracked]) -> Result<Vec<Finding>, CannotRun> {
    let tracked: BTreeSet<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let (axioms, mut findings) =
        Allowances::read(AXIOMS_LIST, list_text(files, AXIOMS_LIST)?, &tracked);
    let (natives, native_findings) =
        Allowances::read(NATIVES_LIST, list_text(files, NATIVES_LIST)?, &tracked);
    findings.extend(native_findings);
    let lists = Lists {
        axioms: &axioms,
        natives: &natives,
    };
    for file in files {
        let Some(text) = &file.text else {
            continue;
        };
        if is_project(&file.path) {
            findings.extend(judge_project(&file.path, text, lists)?);
        } else if has_extension(&file.path, "antt") {
            findings.extend(judge_antt_file(&file.path, text, &axioms));
        }
    }
    Ok(findings)
}

fn judge_antt_file(path: &str, text: &str, axioms: &Allowances) -> Vec<Finding> {
    let unallowed = code::assumed(text)
        .into_iter()
        .filter(|assumed| !axioms.allows(path, &assumed.entry));
    unallowed
        .map(|assumed| {
            let what = if assumed.is_axiom {
                format!("the file declares the axiom {}", assumed.entry)
            } else {
                format!("the file leaves the hole {}", assumed.entry)
            };
            Finding::refusal(
                Location::line(path, assumed.line),
                format!("{what}, which {AXIOMS_LIST} does not allow in this file"),
                format!("Prove it instead, or add `{path} {}` to {AXIOMS_LIST} and say why in the commit", assumed.entry),
            )
        })
        .collect()
}

fn list_text<'a>(files: &'a [Tracked], list: &str) -> Result<&'a str, CannotRun> {
    files
        .iter()
        .find(|file| file.path == list)
        .and_then(|file| file.text.as_deref())
        .ok_or_else(|| {
            CannotRun::new(
                format!("{list} is not tracked"),
                "Add it, empty or with one `<path> <entry>` per line that the proofs need",
            )
        })
}

fn is_project(path: &str) -> bool {
    path.rsplit('/').next() == Some(PROJECT_FILE)
}

#[cfg(test)]
mod tests;
