//! The rules of the commit form, judged on one commit at a time.

use check::git::{Change, Commit, CommitId};
use check::{Finding, LineCount, LineNumber, Location};

use check::message::Message;

/// The commit types the standard allows.
pub const TYPES: [&str; 11] = [
    "spec", "theory", "feat", "fix", "proof", "test", "docs", "build", "refactor", "perf", "chore",
];

/// The longest subject, in characters.
pub const MAX_SUBJECT_CHARACTERS: usize = 72;

/// Changed lines past which a commit draws a warning.
pub const MAX_CHANGED_LINES: LineCount = LineCount::new(200);

/// A commit with what the repository records about it.
#[derive(Clone, Copy, Debug)]
pub struct Recorded<'a> {
    /// The commit.
    pub commit: &'a Commit,
    /// The files it changes against its first parent.
    pub changes: &'a [Change],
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
    findings.extend(judge_size(recorded.changes, id));
    findings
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
