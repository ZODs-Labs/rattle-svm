//! The rules of the commit form, judged on one commit at a time.

use std::collections::BTreeSet;

use check::git::{Change, Commit, CommitId};
use check::ids::{ListError, parse_list};
use check::{Finding, LineCount, LineNumber, Location};

use check::message::{Line, Message, Trailer, TrailerKey, split_trailer};

/// The commit types the standard allows.
pub const TYPES: [&str; 11] = [
    "spec", "theory", "feat", "fix", "proof", "test", "docs", "build", "refactor", "perf", "chore",
];

/// The longest subject, in characters.
pub const MAX_SUBJECT_CHARACTERS: usize = 72;

/// Changed lines past which a commit draws a warning.
pub const MAX_CHANGED_LINES: LineCount = LineCount::new(200);

/// Trailer keys that tools add and the standard refuses, matched ignoring case.
const FOREIGN_TRAILERS: [&str; 2] = ["co-authored-by", "signed-off-by"];

/// A commit with what the repository records about it.
#[derive(Clone, Copy, Debug)]
pub struct Recorded<'a> {
    /// The commit.
    pub commit: &'a Commit,
    /// The files it changes against its first parent.
    pub changes: &'a [Change],
    /// Every file and folder path in its tree.
    pub tree: &'a BTreeSet<String>,
}

/// The one finding when HEAD's history does not contain `base`, so no commit after it can be told.
#[must_use]
pub fn missing_base(base: &CommitId) -> Finding {
    Finding::refusal(
        Location::commit(base),
        format!(
            "the history of HEAD does not contain the base commit {}",
            base.short()
        ),
        "Rebase the branch onto the main line",
    )
}

/// Every finding on one commit.
#[must_use]
pub fn judge_commit(recorded: &Recorded<'_>) -> Vec<Finding> {
    let id = &recorded.commit.id;
    let at = |line: LineNumber| Location::commit_line(id, line);
    let message = Message::read(&recorded.commit.message);
    let mut findings = Vec::new();
    if recorded.commit.parents.len() > 1 {
        findings.push(Finding::refusal(
            Location::commit(id),
            "the commit is a merge",
            "Rebase the branch and land it by fast-forward, so that history stays linear",
        ));
    }
    findings.extend(crate::subject::judge_subject(
        &message.subject,
        recorded.changes,
        at,
    ));
    findings.extend(judge_layout(&message, at));
    findings.extend(judge_trailers(&message, recorded.tree, at));
    findings.extend(judge_unspaced_trailers(&message, at));
    findings.extend(judge_size(recorded.changes, id));
    findings
}

fn judge_layout(message: &Message<'_>, at: impl Fn(LineNumber) -> Location) -> Vec<Finding> {
    let separate = "Separate the subject from the body by exactly one blank line";
    let second_line = LineNumber::at_index(1);
    if message.paragraphs.is_empty() {
        let problem = "the message has no body";
        return vec![Finding::refusal(
            at(LineNumber::FIRST),
            problem,
            "Say why, in at least one sentence",
        )];
    }
    let mut findings = Vec::new();
    match message.blank_lines_after_subject.get() {
        0 => findings.push(Finding::refusal(
            at(second_line),
            "the subject runs onto a second line",
            separate,
        )),
        1 => {}
        _ => findings.push(Finding::refusal(
            at(second_line),
            "more than one blank line follows the subject",
            separate,
        )),
    }
    if message.body().is_empty() {
        let problem = "the message holds trailers and no body";
        findings.push(Finding::refusal(
            at(LineNumber::FIRST),
            problem,
            "Say why, in at least one sentence, above the trailers",
        ));
    }
    let last_body = message.body().len().checked_sub(1);
    for (index, paragraph) in message.body().iter().enumerate() {
        let is_last = message.trailer_block().is_none() && Some(index) == last_body;
        findings.extend(
            paragraph
                .iter()
                .filter(|line| names_a_trailer(line))
                .map(|line| stray_trailer(line, is_last, &at)),
        );
    }
    findings
}

/// Lines that start with a trailer key and a colon with no space after it, which a reader of the
/// message takes for prose.
fn judge_unspaced_trailers(
    message: &Message<'_>,
    at: impl Fn(LineNumber) -> Location,
) -> Vec<Finding> {
    let lines = message.paragraphs.iter().flatten();
    lines
        .filter_map(|line| {
            let (key, rest) = line.text.split_once(':')?;
            let is_key = TrailerKey::parse(key).is_some()
                || FOREIGN_TRAILERS.contains(&key.to_ascii_lowercase().as_str());
            (is_key && !rest.starts_with(' ')).then(|| {
                Finding::refusal(
                    at(line.number),
                    format!("the trailer {key} has no space after its colon"),
                    "Write it as `Key: value`",
                )
            })
        })
        .collect()
}

fn names_a_trailer(line: &Line<'_>) -> bool {
    split_trailer(line.text).is_some_and(|(key, _)| {
        TrailerKey::parse(key).is_some()
            || FOREIGN_TRAILERS.contains(&key.to_ascii_lowercase().as_str())
    })
}

fn stray_trailer(
    line: &Line<'_>,
    is_last_paragraph: bool,
    at: &impl Fn(LineNumber) -> Location,
) -> Finding {
    if is_last_paragraph {
        Finding::refusal(
            at(line.number),
            "the last paragraph mixes trailers and prose",
            "Put the trailers in a paragraph of their own, at the end",
        )
    } else {
        Finding::refusal(
            at(line.number),
            "a trailer stands before the last paragraph",
            "Move it into the trailer paragraph at the end",
        )
    }
}

fn judge_trailers(
    message: &Message<'_>,
    tree: &BTreeSet<String>,
    at: impl Fn(LineNumber) -> Location,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut seen: Vec<TrailerKey> = Vec::new();
    for trailer in message.trailers() {
        let Some(key) = TrailerKey::parse(trailer.key) else {
            findings.push(Finding::refusal(
                at(trailer.line),
                format!("the trailer {} is not one the standard allows", trailer.key),
                "Use only Req, Hazard, Verified, ADR and Deviation",
            ));
            continue;
        };
        if seen.contains(&key) {
            let problem = format!("the trailer {} appears twice", key.name());
            findings.push(Finding::refusal(
                at(trailer.line),
                problem,
                "Put all its values on one line",
            ));
        }
        seen.push(key);
        findings.extend(judge_value(key, &trailer, tree).map(|problem| {
            Finding::refusal(
                at(trailer.line),
                problem,
                "Write the values separated by a comma and a space",
            )
        }));
    }
    findings
}

fn judge_value(key: TrailerKey, trailer: &Trailer<'_>, tree: &BTreeSet<String>) -> Option<String> {
    let Some(kind) = key.id_kind() else {
        return judge_verified(trailer.value, tree);
    };
    match parse_list(trailer.value, kind) {
        Ok(_) => None,
        Err(ListError::Empty) => Some(format!("the trailer {} has no value", key.name())),
        Err(ListError::NotAnId(part)) => {
            Some(format!("`{part}` is not an ID that {} takes", key.name()))
        }
        Err(ListError::Repeated(id)) => {
            Some(format!("the trailer {} names {id} twice", key.name()))
        }
    }
}

fn judge_verified(value: &str, tree: &BTreeSet<String>) -> Option<String> {
    let mut seen = BTreeSet::new();
    value.split(", ").find_map(|path| {
        if !seen.insert(path) {
            return Some(format!("Verified names {path} twice"));
        }
        (!tree.contains(path))
            .then(|| format!("Verified names `{path}`, which is not in the commit's tree"))
    })
}

fn judge_size(changes: &[Change], id: &CommitId) -> Option<Finding> {
    let changed_lines = LineCount::new(
        changes
            .iter()
            .map(|c| c.added_lines.get() + c.deleted_lines.get())
            .sum(),
    );
    (changed_lines > MAX_CHANGED_LINES).then(|| {
        Finding::warning(
            Location::commit(id),
            format!("the commit changes {changed_lines} lines, over {MAX_CHANGED_LINES}"),
            "Split it if it holds more than one idea",
        )
    })
}

#[cfg(test)]
mod tests;
