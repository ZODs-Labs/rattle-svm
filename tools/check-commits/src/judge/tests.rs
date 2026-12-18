use check::git::{Change, Commit, CommitId, Identity};

use super::*;

const HASH: &str = "0123456789abcdef0123456789abcdef01234567";
const CLEAN: &str = "feat(tools): add a check\n\nThe tree needs it.\n\nReq: RQ-VER-007\nHazard: HZ-1\nVerified: tools/a.rs\n";

fn person() -> Identity {
    Identity {
        name: "A".to_owned(),
        email: "a@example.invalid".to_owned(),
    }
}

fn commit(message: &str, parents: usize) -> Commit {
    Commit {
        id: CommitId::parse(HASH).unwrap(),
        parents: (0..parents)
            .map(|_| CommitId::parse(HASH).unwrap())
            .collect(),
        author: person(),
        committer: person(),
        message: message.to_owned(),
    }
}

fn judge_with(commit: &Commit, added_lines: usize) -> Vec<String> {
    let changes = [Change {
        path: "tools/a.rs".to_owned(),
        added_lines: LineCount::new(added_lines),
        deleted_lines: LineCount::new(1),
    }];
    let recorded = Recorded {
        commit,
        changes: &changes,
    };
    judge_commit(&recorded)
        .iter()
        .map(|finding| finding.render("check-commits"))
        .collect()
}

fn judge(message: &str) -> Vec<String> {
    judge_with(&commit(message, 1), 1)
}

/// Verifies RQ-VER-007.
#[test]
fn passes_a_commit_in_the_standard_form() {
    assert_eq!(judge(CLEAN), Vec::<String>::new());
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_merge_commit() {
    assert_eq!(
        judge_with(&commit(CLEAN, 2), 1),
        [
            "commit 0123456789ab: check-commits: the commit is a merge. Rebase the branch and land it by fast-forward, so that history stays linear."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn warns_on_a_commit_over_200_changed_lines_and_still_passes() {
    assert_eq!(judge_with(&commit(CLEAN, 1), 199), Vec::<String>::new());
    assert_eq!(
        judge_with(&commit(CLEAN, 1), 200),
        [
            "commit 0123456789ab: check-commits: warning: the commit changes 201 lines, over 200. Split it if it holds more than one idea."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_history_that_does_not_contain_the_base() {
    let base = CommitId::parse(HASH).unwrap();
    assert_eq!(
        missing_base(&base).render("check-commits"),
        "commit 0123456789ab: check-commits: the history of HEAD does not contain the base commit 0123456789ab. Rebase the branch onto the main line."
    );
}
