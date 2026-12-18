use super::*;

const REQUIREMENTS: &str = "| ID | Requirement | Parent | Hazard | Tier | Method |\n|---|---|---|---|---|---|\n| RQ-VER-001 | It shall check. | — | HZ-1 | T1 | Test |\n| RQ-VER-002 | It shall refuse. | RQ-VER-001 | HZ-1, HZ-6 | T1 | Test |\n";
const HAZARDS: &str = "| ID | Hazard | Cause | Control |\n|---|---|---|---|\n| HZ-1 | Funds move. | A bug. | Proof. |\n| HZ-6 | A reader is misled. | Prose. | Review. |\n";
const NONCONFORMANCES: &str = "| ID | Fault | Cause | Should have been caught by | Guard added | Requirement |\n|---|---|---|---|---|---|\n";
const DEVIATIONS: &str = "| ID | Rule | Why | Accepted by | Until |\n|---|---|---|---|---|\n| DEV-001 | A rule. | A reason. | the owner | the next milestone |\n";
const HASH: &str = "0123456789abcdef0123456789abcdef01234567";

fn snapshot() -> Snapshot {
    let mut snapshot = Snapshot::default();
    for (path, text) in [
        (REQUIREMENTS_PATH, REQUIREMENTS),
        (HAZARDS_PATH, HAZARDS),
        (NONCONFORMANCES_PATH, NONCONFORMANCES),
        (DEVIATIONS_PATH, DEVIATIONS),
        ("docs/adr/0001-solana-as-a-platform.md", "# ADR-0001\n"),
    ] {
        snapshot.files.insert(path.to_owned(), text.to_owned());
        snapshot.tracked.insert(path.to_owned());
    }
    snapshot
}

fn with_file(mut snapshot: Snapshot, path: &str, text: &str) -> Snapshot {
    snapshot.files.insert(path.to_owned(), text.to_owned());
    snapshot.tracked.insert(path.to_owned());
    snapshot
}

fn with_commit(mut snapshot: Snapshot, message: &str) -> Snapshot {
    snapshot.commits.push(TracedCommit {
        id: CommitId::parse(HASH).unwrap(),
        message: message.to_owned(),
        changes_only_the_trace: false,
    });
    snapshot
}

fn problems(snapshot: &Snapshot) -> Vec<String> {
    assess(snapshot)
        .unwrap()
        .findings
        .iter()
        .map(|f| f.render("check-trace"))
        .collect()
}

/// Verifies RQ-VER-006.
#[test]
fn passes_records_whose_every_citation_exists() {
    let snapshot = with_file(
        with_file(snapshot(), "tools/t/Cargo.toml", ""),
        "tools/t/tests/a.rs",
        "/// Verifies RQ-VER-002.\n#[test]\nfn t() {}\n",
    );
    let snapshot = with_commit(
        snapshot,
        "feat(a): b\n\nWhy.\n\nReq: RQ-VER-001\nHazard: HZ-6\nADR: ADR-0001\nDeviation: DEV-001\n",
    );
    assert_eq!(problems(&snapshot), Vec::<String>::new());
}

/// Verifies RQ-VER-006.
#[test]
fn cannot_run_without_the_records_and_names_each_missing_one() {
    let mut snapshot = snapshot();
    snapshot.files.remove(HAZARDS_PATH);
    snapshot.files.remove(DEVIATIONS_PATH);
    assert_eq!(
        assess(&snapshot).unwrap_err().problem(),
        "the assurance records are not tracked: docs/assurance/HAZARDS.md, docs/assurance/DEVIATIONS.md"
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_duplicate_requirement_id() {
    let text =
        format!("{REQUIREMENTS}| RQ-VER-002 | It shall also refuse. | — | HZ-1 | T1 | Test |\n");
    let snapshot = with_file(snapshot(), REQUIREMENTS_PATH, &text);
    assert_eq!(
        problems(&snapshot),
        [
            "docs/assurance/REQUIREMENTS.md:5: check-trace: RQ-VER-002 is used by an earlier row. Give the row an ID of its own; IDs are never reused."
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_duplicate_hazard_id() {
    let text = format!("{HAZARDS}| HZ-1 | Again. | A. | B. |\n");
    assert_eq!(
        problems(&with_file(snapshot(), HAZARDS_PATH, &text)).len(),
        1
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_cycle_of_parents_once_at_its_first_row() {
    let text = "| ID | Requirement | Parent | Hazard | Tier | Method |\n|---|---|---|---|---|---|\n| RQ-VER-001 | It shall a. | RQ-VER-003 | HZ-1 | T1 | Test |\n| RQ-VER-002 | It shall b. | RQ-VER-001 | HZ-1 | T1 | Test |\n| RQ-VER-003 | It shall c. | RQ-VER-002 | HZ-1 | T1 | Test |\n| RQ-VER-004 | It shall d. | RQ-VER-004 | HZ-1 | T1 | Test |\n";
    assert_eq!(
        problems(&with_file(snapshot(), REQUIREMENTS_PATH, text)),
        [
            "docs/assurance/REQUIREMENTS.md:3: check-trace: the parents of RQ-VER-001, RQ-VER-002, RQ-VER-003 form a cycle. Give each requirement a parent above it, or `—`.",
            "docs/assurance/REQUIREMENTS.md:6: check-trace: the parents of RQ-VER-004 form a cycle. Give each requirement a parent above it, or `—`.",
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_parent_or_hazard_that_does_not_exist() {
    let text = "| ID | Requirement | Parent | Hazard | Tier | Method |\n|---|---|---|---|---|---|\n| RQ-VER-001 | It shall a. | RQ-VER-009 | HZ-1, HZ-7 | T1 | Test |\n";
    assert_eq!(
        problems(&with_file(snapshot(), REQUIREMENTS_PATH, text)),
        [
            "docs/assurance/REQUIREMENTS.md:3: check-trace: RQ-VER-009 is cited and does not exist in docs/assurance/REQUIREMENTS.md. Cite an ID that exists, or add it.",
            "docs/assurance/REQUIREMENTS.md:3: check-trace: HZ-7 is cited and does not exist in docs/assurance/HAZARDS.md. Cite an ID that exists, or add it.",
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_nonconformance_that_names_a_missing_requirement() {
    let text = format!("{NONCONFORMANCES}| NC-001 | F | C | S | G | RQ-VER-009 |\n");
    assert_eq!(
        problems(&with_file(snapshot(), NONCONFORMANCES_PATH, &text)).len(),
        1
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_test_that_verifies_a_missing_requirement() {
    let snapshot = with_file(
        with_file(snapshot(), "tools/t/Cargo.toml", ""),
        "tools/t/tests/a.rs",
        "/// Verifies RQ-VER-099.\n#[test]\nfn t() {}\n",
    );
    assert_eq!(
        problems(&snapshot),
        [
            "tools/t/tests/a.rs:1: check-trace: RQ-VER-099 is cited and does not exist in docs/assurance/REQUIREMENTS.md. Cite an ID that exists, or add it."
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_each_kind_of_trailer_citation_that_does_not_exist() {
    for (trailer, record) in [
        ("Req: RQ-VER-099", "REQUIREMENTS.md"),
        ("Hazard: HZ-9", "HAZARDS.md"),
        ("ADR: ADR-0002", "docs/adr/"),
        ("Deviation: DEV-002", "DEVIATIONS.md"),
    ] {
        let found = problems(&with_commit(
            snapshot(),
            &format!("feat(a): b\n\nWhy.\n\n{trailer}\n"),
        ));
        assert_eq!(found.len(), 1, "{trailer}");
        assert!(
            found[0].starts_with("commit 0123456789ab:5: check-trace: "),
            "{found:?}"
        );
        assert!(found[0].contains(record), "{found:?}");
    }
}

/// Verifies RQ-VER-006.
#[test]
fn finds_an_adr_only_by_its_own_file_in_docs_adr() {
    let message = "feat(a): b\n\nWhy.\n\nADR: ADR-0003\n";
    let nested = with_file(snapshot(), "docs/adr/0003-x/inner.md", "x");
    assert_eq!(problems(&with_commit(nested, message)).len(), 1);
    let other = with_file(snapshot(), "docs/adr/0003-x.txt", "x");
    assert_eq!(problems(&with_commit(other, message)).len(), 1);
    let own = with_file(snapshot(), "docs/adr/0003-x-details.md", "x");
    assert_eq!(problems(&with_commit(own, message)), Vec::<String>::new());
}

/// Verifies RQ-VER-049.
#[test]
fn refuses_a_verifies_line_in_a_file_its_crate_never_reaches() {
    let snapshot = with_file(snapshot(), "verify/runner/Cargo.toml", "");
    let snapshot = with_file(snapshot, "verify/runner/src/lib.rs", "pub mod run;\n");
    let snapshot = with_file(snapshot, "verify/runner/src/run.rs", "");
    let snapshot = with_file(
        snapshot,
        "verify/runner/src/orphan.rs",
        "/// Verifies RQ-VER-002.\n#[test]\nfn never_runs() {\n    assert!(false);\n}\n",
    );
    assert_eq!(
        problems(&snapshot),
        [
            "verify/runner/src/orphan.rs:1: check-trace: the test below this Verifies line is in a file that no `mod` of its crate reaches, so it never runs. Declare the file with `mod` in its crate, or cite the requirement from a test that runs."
        ]
    );
    assert_eq!(assess(&snapshot).unwrap().citations, Vec::<Citation>::new());
}
