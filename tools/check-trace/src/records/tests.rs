use super::*;

const HEAD: &str = "## Verification\n\n| ID | Requirement | Parent | Hazard | Tier | Method |\n|---|---|---|---|---|---|\n";

fn requirements(rows: &str) -> Read<Requirement> {
    read_requirements(&format!("{HEAD}{rows}"))
}

fn problems(rows: &str) -> Vec<String> {
    requirements(rows)
        .findings
        .iter()
        .map(|f| f.render("check-trace"))
        .collect()
}

/// Verifies RQ-VER-006.
#[test]
fn reads_a_requirement_row_in_full() {
    let read = requirements(
        "| RQ-VER-002 | It shall work. | RQ-VER-001 | HZ-1, HZ-6 | T1 | Test, Inspection |\n",
    );
    assert_eq!(read.findings, Vec::<Finding>::new());
    let requirement = &read.rows[0];
    assert_eq!(requirement.id.as_str(), "RQ-VER-002");
    assert_eq!(
        requirement.parent.as_ref().map(Id::as_str),
        Some("RQ-VER-001")
    );
    assert_eq!(requirement.hazards.len(), 2);
    assert_eq!(requirement.line.get(), 5);
}

/// Verifies RQ-VER-006.
#[test]
fn reads_a_top_level_requirement_and_a_withdrawn_one() {
    let read = requirements(
        "| RQ-VER-001 | It shall work. | — | HZ-1 | T1 | Test |\n| RQ-VER-002 | Withdrawn: no longer needed. | — | HZ-1 | T1 | Test |\n",
    );
    assert_eq!(read.findings, Vec::<Finding>::new());
    assert_eq!(read.rows[0].parent, None);
    assert_eq!(read.rows.len(), 2);
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_requirement_id_out_of_form() {
    assert_eq!(
        problems("| RQ-VER-1 | It shall work. | — | HZ-1 | T1 | Test |\n"),
        [
            "docs/assurance/REQUIREMENTS.md:5: check-trace: `RQ-VER-1` is not an ID of the form this record takes. Write the ID in its exact form."
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_requirement_without_shall() {
    assert_eq!(
        problems("| RQ-VER-001 | It works. | — | HZ-1 | T1 | Test |\n"),
        [
            "docs/assurance/REQUIREMENTS.md:5: check-trace: the requirement has no \"shall\". State it as one testable sentence with \"shall\"."
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_each_malformed_cell_of_a_requirement() {
    for row in [
        "| RQ-VER-001 | It shall work. | RQ-VER-1 | HZ-1 | T1 | Test |\n",
        "| RQ-VER-001 | It shall work. | - | HZ-1 | T1 | Test |\n",
        "| RQ-VER-001 | It shall work. | — | — | T1 | Test |\n",
        "| RQ-VER-001 | It shall work. | — | HZ-1,HZ-2 | T1 | Test |\n",
        "| RQ-VER-001 | It shall work. | — | HZ-1 | T4 | Test |\n",
        "| RQ-VER-001 | It shall work. | — | HZ-1 | T1 | Tests |\n",
        "| RQ-VER-001 | It shall work. | — | HZ-1 | T1 | Test, Test |\n",
        "| RQ-VER-001 | It shall work. | — | HZ-1 | T1 |  |\n",
    ] {
        assert_eq!(problems(row).len(), 1, "{row}");
    }
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_an_empty_requirement_cell() {
    let found = problems("| RQ-VER-001 |  | — | HZ-1 | T1 | Test |\n");
    assert!(found.contains(&"docs/assurance/REQUIREMENTS.md:5: check-trace: cell 2 of the row is empty. Fill it in.".to_owned()), "{found:?}");
}

/// Verifies RQ-VER-006.
#[test]
fn reads_hazards_nonconformances_and_deviations() {
    let hazards = read_hazards(
        "| ID | Hazard | Cause | Control |\n|---|---|---|---|\n| HZ-1 | Funds move. | A bug. | Proof. |\n",
    );
    assert_eq!((hazards.rows.len(), hazards.findings.len()), (1, 0));
    assert_eq!(hazards.rows[0].sentence, "Funds move.");
    let nonconformances = read_nonconformances(
        "| ID | Fault | Cause | Should have been caught by | Guard added | Requirement |\n|---|---|---|---|---|---|\n| NC-001 | F | C | S | G | RQ-VER-001, RQ-VER-002 |\n| NC-002 | F | C | S | G | — |\n",
    );
    assert_eq!(nonconformances.findings, Vec::<Finding>::new());
    assert_eq!(nonconformances.rows[0].requirements.len(), 2);
    let deviations =
        read_deviations("| ID | Rule | Why | Accepted by | Until |\n|---|---|---|---|---|\n");
    assert_eq!((deviations.rows.len(), deviations.findings.len()), (0, 0));
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_hazard_id_out_of_form_and_an_empty_cause() {
    let hazards = read_hazards(
        "| ID | Hazard | Cause | Control |\n|---|---|---|---|\n| HZ-01 | Funds move. | A bug. | Proof. |\n| HZ-2 | Funds move. |  | Proof. |\n",
    );
    assert_eq!(hazards.findings.len(), 2);
    assert_eq!(hazards.rows.len(), 1);
}
