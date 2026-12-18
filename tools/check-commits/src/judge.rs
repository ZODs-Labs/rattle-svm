//! The rules of the commit form, judged on one commit at a time.

use check::git::{Change, Commit, CommitId};
use check::{Finding, LineCount, Location};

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
    let mut findings = Vec::new();
    if recorded.commit.parents.len() > 1 {
        findings.push(Finding::refusal(
            Location::commit(id),
            "the commit is a merge",
            "Rebase the branch and land it by fast-forward, so that history stays linear",
        ));
    }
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
