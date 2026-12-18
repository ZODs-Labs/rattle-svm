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
