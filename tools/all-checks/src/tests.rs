use super::*;

fn names(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

fn runs(endings: [Ending; 7]) -> Vec<Run> {
    CHECKS
        .into_iter()
        .zip(endings)
        .map(|(check, ending)| Run { check, ending })
        .collect()
}

const ALL_PASSED: [Ending; 7] = [Ending::Exited(0); 7];

fn with(index: usize, ending: Ending) -> [Ending; 7] {
    let mut endings = ALL_PASSED;
    endings[index] = ending;
    endings
}

/// Verifies RQ-VER-010.
#[test]
fn selects_every_check_in_its_fixed_order_when_none_is_named() {
    assert_eq!(select(&[]).unwrap(), CHECKS);
}

/// Verifies RQ-VER-010.
#[test]
fn selects_the_named_checks_once_each_in_the_fixed_order() {
    let named = names(&["check-private", "check-commits", "check-private"]);
    assert_eq!(select(&named).unwrap(), ["check-commits", "check-private"]);
}

/// Verifies RQ-VER-010.
#[test]
fn cannot_run_a_check_that_does_not_exist() {
    let error = select(&names(&["check-commits", "check-everything"])).unwrap_err();
    let report = check::conclude(CHECK, check::Conclusion::CannotRun(error));
    assert_eq!(
        report.stderr,
        "check-all: cannot run: there is no check named check-everything. Name one or more of check-layers, check-trace, check-commits, check-comments, check-private, check-proofs, check-trusted.\n"
    );
}

/// Verifies RQ-VER-010.
#[test]
fn passes_and_prints_every_check_when_every_check_ran_and_passed() {
    let summary = summarize(&runs(ALL_PASSED));
    assert_eq!(summary.verdict, Verdict::Passed);
    assert_eq!(
        summary.table,
        "check           ran      result\n\
         check-layers    ran      passed\n\
         check-trace     ran      passed\n\
         check-commits   ran      passed\n\
         check-comments  ran      passed\n\
         check-private   ran      passed\n\
         check-proofs    ran      passed\n\
         check-trusted   ran      passed\n"
    );
}

/// Verifies RQ-VER-010.
#[test]
fn fails_when_one_check_fails() {
    let summary = summarize(&runs(with(2, Ending::Exited(1))));
    assert_eq!(summary.verdict, Verdict::Failed);
    assert!(summary.table.contains("check-commits   ran      failed\n"));
}

/// Verifies RQ-VER-010.
#[test]
fn does_not_pass_when_one_check_cannot_run_and_names_it() {
    let summary = summarize(&runs(with(1, Ending::Exited(2))));
    assert_eq!(summary.verdict, Verdict::CannotRun);
    assert!(
        summary
            .table
            .contains("check-trace     ran      cannot run\n")
    );
}

/// Verifies RQ-VER-010.
#[test]
fn does_not_pass_when_one_check_was_skipped_and_names_it() {
    let summary = summarize(&runs(with(4, Ending::Exited(3))));
    assert_eq!(summary.verdict, Verdict::Skipped);
    assert!(summary.table.contains("check-private   skipped  SKIPPED\n"));
}

/// Verifies RQ-VER-010.
#[test]
fn does_not_pass_a_check_that_ended_in_any_other_way() {
    for (ending, shown) in [
        (Ending::Exited(101), "ended with exit status 101"),
        (Ending::Killed, "stopped by a signal"),
        (Ending::NotStarted, "could not start"),
    ] {
        let summary = summarize(&runs(with(0, ending)));
        assert_eq!(summary.verdict, Verdict::CannotRun, "{shown}");
        assert!(summary.table.contains(shown), "{shown}");
    }
}

/// Verifies RQ-VER-010.
#[test]
fn reports_a_failure_before_a_check_that_could_not_run_or_was_skipped() {
    let endings = [
        Ending::Exited(2),
        Ending::Exited(3),
        Ending::Exited(1),
        Ending::Exited(0),
        Ending::Exited(2),
        Ending::Exited(0),
        Ending::Exited(0),
    ];
    assert_eq!(summarize(&runs(endings)).verdict, Verdict::Failed);
}

/// Verifies RQ-VER-010.
#[test]
fn reports_a_check_that_could_not_run_before_a_skipped_one() {
    let mut endings = with(4, Ending::Exited(3));
    endings[0] = Ending::Exited(2);
    assert_eq!(summarize(&runs(endings)).verdict, Verdict::CannotRun);
}

/// Verifies RQ-VER-010.
#[test]
fn prints_a_table_for_the_checks_it_was_asked_for_only() {
    let summary = summarize(&[Run {
        check: "check-comments",
        ending: Ending::Exited(0),
    }]);
    assert_eq!(
        summary.table,
        "check           ran      result\ncheck-comments  ran      passed\n"
    );
}
