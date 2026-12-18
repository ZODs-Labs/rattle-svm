use check::LineCount;
use check::git::CommitId;

use super::*;

fn changes(paths: &[&str]) -> Vec<Change> {
    paths
        .iter()
        .map(|path| Change {
            path: (*path).to_owned(),
            added_lines: LineCount::new(1),
            deleted_lines: LineCount::default(),
        })
        .collect()
}

fn judge(subject: &str, paths: &[&str]) -> Vec<String> {
    let line = Line {
        number: LineNumber::FIRST,
        text: subject,
    };
    let commit = CommitId::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    judge_subject(&line, &changes(paths), |n| {
        Location::commit_line(&commit, n)
    })
    .iter()
    .map(|finding| finding.render("check-commits"))
    .collect()
}

fn problems(subject: &str, paths: &[&str]) -> usize {
    judge(subject, paths).len()
}

/// Verifies RQ-VER-007.
#[test]
fn passes_a_subject_in_form_whose_scope_names_a_changed_folder() {
    assert_eq!(
        judge(
            "feat(check-commits): refuse a bad form",
            &["tools/check-commits/src/lib.rs"]
        ),
        Vec::<String>::new()
    );
}

/// Verifies RQ-VER-007.
#[test]
fn accepts_a_scope_that_names_a_file_without_its_extension_or_leading_dot() {
    assert_eq!(
        problems("chore(gitignore): ignore output", &[".gitignore"]),
        0
    );
    assert_eq!(
        problems("build(cargo): lock the crates", &["tools/Cargo.lock"]),
        0
    );
    assert_eq!(problems("docs(readme): say more", &["README.md"]), 0);
    assert_eq!(
        problems("build(check-all): run them", &["tools/check-all"]),
        0
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_scope_that_names_nothing_the_commit_changes() {
    assert_eq!(
        judge("feat(svm): add a thing", &["tools/a.rs"]),
        [
            "commit 0123456789ab:1: check-commits: the scope `svm` names no file or folder the commit changes. Name the folder or file the commit changes."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_scope_that_matches_only_part_of_a_name() {
    assert_eq!(
        problems(
            "feat(check): add a thing",
            &["tools/check-commits/src/lib.rs"]
        ),
        1
    );
    assert_eq!(problems("feat(main.rs): add a thing", &["src/main.rs"]), 1);
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_each_way_of_parking_unfinished_work() {
    for subject in [
        "wip: half",
        "WIP: half",
        "fixup! feat(a): b",
        "squash! feat(a): b",
    ] {
        let findings = judge(subject, &["a"]);
        assert_eq!(findings.len(), 1, "{subject}");
        assert!(
            findings[0].contains("which marks work that must not land"),
            "{subject}"
        );
    }
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_subject_of_73_characters_and_passes_one_of_72() {
    let at_limit = format!("feat(a): {}", "x".repeat(63));
    assert_eq!(at_limit.chars().count(), 72);
    assert_eq!(problems(&at_limit, &["a"]), 0);
    let over = format!("{at_limit}x");
    assert_eq!(
        judge(&over, &["a"]),
        [
            "commit 0123456789ab:1: check-commits: the subject is 73 characters, over 72. Shorten it and say the rest in the body."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_subject_out_of_form() {
    for subject in [
        "add a thing",
        "feat: add a thing",
        "feat(a):add",
        "feat(a) : add",
        "",
    ] {
        assert_eq!(problems(subject, &["a"]), 1, "{subject}");
    }
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_type_the_standard_lacks() {
    assert_eq!(
        judge("feature(a): add", &["a"]),
        [
            "commit 0123456789ab:1: check-commits: `feature` is not a commit type of the standard. Write it as `type(scope): what is now true`."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_scope_with_capitals_spaces_or_nothing() {
    assert_eq!(problems("feat(Check): add", &["check"]), 1);
    assert_eq!(problems("feat(a b): add", &["a"]), 1);
    assert_eq!(problems("feat(): add", &["a"]), 1);
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_subject_that_ends_with_a_full_stop() {
    assert_eq!(
        judge("feat(a): add a thing.", &["a"]),
        [
            "commit 0123456789ab:1: check-commits: the subject ends with a full stop. Write it as `type(scope): what is now true`."
        ]
    );
}

/// Verifies RQ-VER-007.
#[test]
fn refuses_a_description_that_is_empty_or_padded() {
    assert_eq!(problems("feat(a): ", &["a"]), 1);
    assert_eq!(problems("feat(a):  add", &["a"]), 1);
    assert_eq!(problems("feat(a): add ", &["a"]), 1);
}
