use std::collections::BTreeSet;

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
    let tree: BTreeSet<String> = ["tools", "tools/a.rs"].map(str::to_owned).into();
    let recorded = Recorded {
        commit,
        changes: &changes,
        tree: &tree,
    };
    judge_commit(&recorded)
        .iter()
        .map(|finding| finding.render("check-commits"))
        .collect()
}

fn judge(message: &str) -> Vec<String> {
    judge_with(&commit(message, 1), 1)
}

fn replaced(from: &str, to: &str) -> String {
    assert!(CLEAN.contains(from));
    CLEAN.replacen(from, to, 1)
}

/// Verifies RQ-VER-007.
#[test]
fn passes_a_commit_in_the_standard_form() {
    assert_eq!(judge(CLEAN), Vec::<String>::new());
}

/// Verifies RQ-VER-007.
#[test]
fn passes_a_commit_with_a_body_and_no_trailers() {
    assert_eq!(
        judge("feat(tools): add a check\n\nThe tree needs it.\n"),
        Vec::<String>::new()
    );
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
fn refuses_a_message_with_no_body() {
    assert_eq!(
        judge("feat(tools): add a check\n"),
        [
            "commit 0123456789ab:1: check-commits: the message has no body. Say why, in at least one sentence."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_trailers_that_stand_in_for_a_body() {
    assert_eq!(
        judge("feat(tools): add a check\n\nReq: RQ-VER-007\n"),
        [
            "commit 0123456789ab:1: check-commits: the message holds trailers and no body. Say why, in at least one sentence, above the trailers."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_subject_that_runs_onto_a_second_line() {
    let findings = judge(&replaced("check\n\nThe", "check\nThe"));
    assert_eq!(findings.len(), 1);
    assert!(
        findings[0].starts_with(
            "commit 0123456789ab:2: check-commits: the subject runs onto a second line."
        )
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_two_blank_lines_after_the_subject() {
    let findings = judge(&replaced("check\n\nThe", "check\n\n\nThe"));
    assert_eq!(findings.len(), 1);
    assert!(findings[0].contains("more than one blank line follows the subject"));
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_trailer_the_standard_does_not_allow() {
    assert_eq!(
        judge(&replaced(
            "Hazard: HZ-1\n",
            "Hazard: HZ-1\nCo-Authored-By: Someone <s@example.invalid>\n"
        )),
        [
            "commit 0123456789ab:7: check-commits: the trailer Co-Authored-By is not one the standard allows. Use only Req, Hazard, Verified, ADR and Deviation."
        ]
    );
    assert_eq!(
        judge(&replaced(
            "Hazard: HZ-1\n",
            "Hazard: HZ-1\nSigned-off-by: S\n"
        ))
        .len(),
        1
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_trailer_key_given_twice() {
    let findings = judge(&replaced(
        "Hazard: HZ-1\n",
        "Hazard: HZ-1\nReq: RQ-VER-008\n",
    ));
    assert_eq!(findings.len(), 1);
    assert!(findings[0].contains("the trailer Req appears twice. Put all its values on one line."));
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_value_that_is_not_an_id_of_its_key() {
    for (from, to) in [
        ("Req: RQ-VER-007", "Req: HZ-1"),
        ("Req: RQ-VER-007", "Req: RQ-VER-007,RQ-VER-008"),
        ("Hazard: HZ-1", "Hazard: HZ-01"),
        ("Hazard: HZ-1", "ADR: ADR-1"),
        ("Hazard: HZ-1", "Deviation: DEV-01"),
    ] {
        assert_eq!(judge(&replaced(from, to)).len(), 1, "{to}");
    }
    assert_eq!(
        judge(&replaced("Hazard: HZ-1", "Hazard: HZ-1, HZ-1")),
        [
            "commit 0123456789ab:6: check-commits: the trailer Hazard names HZ-1 twice. Write the values separated by a comma and a space."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_verified_path_missing_from_the_commits_tree() {
    assert_eq!(
        judge(&replaced(
            "Verified: tools/a.rs",
            "Verified: tools/a.rs, tools/b.rs"
        )),
        [
            "commit 0123456789ab:7: check-commits: Verified names `tools/b.rs`, which is not in the commit's tree. Write the values separated by a comma and a space."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn accepts_a_verified_folder_of_the_commits_tree() {
    assert_eq!(
        judge(&replaced("Verified: tools/a.rs", "Verified: tools")),
        Vec::<String>::new()
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_trailer_with_no_space_after_its_colon() {
    assert_eq!(
        judge("feat(tools): add a check\n\nThe tree needs it.\n\nReq:RQ-VER-007\n"),
        [
            "commit 0123456789ab:5: check-commits: the trailer Req has no space after its colon. Write it as `Key: value`."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_trailer_before_the_last_paragraph() {
    let message = "feat(tools): add a check\n\nReq: RQ-VER-007\n\nThe tree needs it.\n";
    assert_eq!(
        judge(message),
        [
            "commit 0123456789ab:3: check-commits: a trailer stands before the last paragraph. Move it into the trailer paragraph at the end."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_last_paragraph_that_mixes_trailers_and_prose() {
    let message =
        "feat(tools): add a check\n\nThe tree needs it.\n\nSome prose.\nReq: RQ-VER-007\n";
    assert_eq!(
        judge(message),
        [
            "commit 0123456789ab:6: check-commits: the last paragraph mixes trailers and prose. Put the trailers in a paragraph of their own, at the end."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn passes_prose_that_holds_a_colon_before_the_trailers() {
    assert_eq!(
        judge(&replaced("The tree needs it.", "Note: the tree needs it.")),
        Vec::<String>::new()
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
