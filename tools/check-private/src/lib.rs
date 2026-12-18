//! Refuses any word of the private-word list in a tracked file's path or content, or in a commit's
//! message, author or committer, and any tracked `*.local.md` file.
//!
//! Matching ignores case and counts only where the character before and after is not a letter or
//! digit. An entry's runs of letters and digits match wherever the text holds them in order with
//! any run of other characters between them, line breaks included, so that a name broken across a
//! line or joined by a hyphen is found. A finding names the place and the word's line in the list,
//! never the word, so that a log does not spread it; a path that holds a word is printed with the
//! word masked.

mod words;

use check::git::{Commit, CommitId, Identity};
use check::{Finding, Location};

pub use words::{NoWords, Occurrence, WordList};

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
    findings.extend(list.occurrences_in(&text).into_iter().map(|found| {
        Finding::refusal(
            Location::line(&shown, found.line),
            format!(
                "the line holds word {} of the private-word list",
                found.word
            ),
            "Remove the word; nothing on the list may be published",
        )
    }));
    findings
}

/// The findings on a commit: each line of its message, and its author and committer.
#[must_use]
pub fn judge_commit(commit: &Commit, list: &WordList) -> Vec<Finding> {
    let id = &commit.id;
    let mut findings = judge_identity("author", &commit.author, id, list);
    findings.extend(judge_identity("committer", &commit.committer, id, list));
    findings.extend(
        list.occurrences_in(&commit.message)
            .into_iter()
            .map(|found| {
                Finding::refusal(
                    Location::commit_line(id, found.line),
                    format!(
                        "the message holds word {} of the private-word list",
                        found.word
                    ),
                    "Reword the commit before it lands",
                )
            }),
    );
    findings
}

fn judge_identity(role: &str, person: &Identity, id: &CommitId, list: &WordList) -> Vec<Finding> {
    let parts = [("name", &person.name), ("email", &person.email)];
    let found = parts.into_iter().flat_map(|(part, text)| {
        list.found_in(text)
            .into_iter()
            .map(move |word| (part, word))
    });
    found
        .map(|(part, word)| {
            Finding::refusal(
                Location::commit(id),
                format!("the {role}'s {part} holds word {word} of the private-word list"),
                "Commit again under an identity that holds no private word",
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;
