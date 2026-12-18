//! Refuses any word of the private-word list in a tracked file's path or content, and any tracked
//! `*.local.md` file.
//!
//! Matching ignores case and counts only where the character before and after is not a letter or
//! digit. A finding names the place and the word's line in the list, never the word, so that a log
//! does not spread it; a path that holds a word is printed with the word masked.

mod words;

use check::{Finding, LineNumber, Location};

pub use words::{NoWords, WordList};

/// The name this check reports under.
pub const CHECK: &str = "check-private";

/// The environment variable that names the private-word list.
pub const LIST_VARIABLE: &str = "RATTLE_SVM_PRIVATE_WORDS";

/// The ending of a file name that stays on one machine.
const LOCAL_ENDING: &str = ".local.md";

/// The findings on a tracked file: its path, each line of its content, and whether it is a local file.
#[must_use]
pub fn judge_file(path: &str, contents: &[u8], list: &WordList) -> Vec<Finding> {
    let shown = list.mask(path);
    let mut findings: Vec<Finding> = (list.found_in(path).into_iter())
        .map(|word| {
            Finding::refusal(
                Location::file(&shown),
                format!("the path holds word {word} of the private-word list"),
                "Rename it so that its path holds no private word",
            )
        })
        .collect();
    if path.to_lowercase().ends_with(LOCAL_ENDING) {
        findings.push(Finding::refusal(
            Location::file(&shown),
            "a local file is tracked",
            "Remove it from git with `git rm --cached` and keep it untracked",
        ));
    }
    let text = String::from_utf8_lossy(contents);
    for (index, line) in text.lines().enumerate() {
        findings.extend(list.found_in(line).into_iter().map(|word| {
            Finding::refusal(
                Location::line(&shown, LineNumber::at_index(index)),
                format!("the line holds word {word} of the private-word list"),
                "Remove the word; nothing on the list may be published",
            )
        }));
    }
    findings
}

#[cfg(test)]
mod tests;
