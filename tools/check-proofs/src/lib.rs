//! Refuses, in our tree, an entry of an `AnTT` project file's `axioms` or `native-extensions` unless
//! a list kept in the repository allows it for that file. `AnTT` accepts an axiom its project
//! allows, so the allowance must be visible in review, beside the reason for it.
//!
//! The lists are `tools/allowed-axioms.txt` and `tools/allowed-native-extensions.txt`. Each line
//! names a tracked file and one entry it may hold.

mod allowed;
mod project;

use std::collections::BTreeSet;

use check::{CannotRun, Finding};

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
    path == AXIOMS_LIST || path == NATIVES_LIST || is_project(path)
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
        }
    }
    Ok(findings)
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
