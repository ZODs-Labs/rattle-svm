use super::*;

const REQUIREMENTS: &str = "| ID | Requirement | Parent | Hazard | Tier | Method |\n|---|---|---|---|---|---|\n| RQ-VER-001 | It shall check. | — | HZ-1 | T1 | Test |\n| RQ-VER-002 | It shall refuse. | RQ-VER-001 | HZ-1, HZ-6 | T1 | Test |\n";
const HAZARDS: &str = "| ID | Hazard | Cause | Control |\n|---|---|---|---|\n| HZ-1 | Funds move. | A bug. | Proof. |\n| HZ-6 | A reader is misled. | Prose. | Review. |\n";
const NONCONFORMANCES: &str = "| ID | Fault | Cause | Should have been caught by | Guard added | Requirement |\n|---|---|---|---|---|---|\n";
const DEVIATIONS: &str = "| ID | Rule | Why | Accepted by | Until |\n|---|---|---|---|---|\n| DEV-001 | A rule. | A reason. | the owner | the next milestone |\n";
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
        snapshot(),
        "tools/a.rs",
        "/// Verifies RQ-VER-002.\n#[test]\nfn t() {}\n",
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
        snapshot(),
        "tools/a.rs",
        "/// Verifies RQ-VER-099.\n#[test]\nfn t() {}\n",
    );
    assert_eq!(
        problems(&snapshot),
        [
            "tools/a.rs:1: check-trace: RQ-VER-099 is cited and does not exist in docs/assurance/REQUIREMENTS.md. Cite an ID that exists, or add it."
        ]
    );
}
