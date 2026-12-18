use super::*;

fn line(number: usize) -> LineNumber {
    LineNumber::at_index(number - 1)
}

fn refusal(path: &str, number: usize, problem: &str) -> Finding {
    Finding::refusal(Location::line(path, line(number)), problem, "Fix it")
}

/// Verifies RQ-VER-001.
#[test]
fn renders_a_finding_as_one_line_in_the_standard_form() {
    let finding = refusal("docs/a.md", 7, "the line is wrong");
    assert_eq!(
        finding.render("check-x"),
        "docs/a.md:7: check-x: the line is wrong. Fix it."
    );
}

/// Verifies RQ-VER-001.
#[test]
fn renders_a_whole_file_without_a_line() {
    let finding = Finding::refusal(Location::file("newdir/"), "it has no row", "Add one");
    assert_eq!(
        finding.render("check-x"),
        "newdir/: check-x: it has no row. Add one."
    );
}

/// Verifies RQ-VER-001.
#[test]
fn renders_a_warning_with_its_label() {
    let warning = Finding::warning(Location::file("a.md"), "it is long", "Split it");
    assert_eq!(
        warning.render("check-x"),
        "a.md: check-x: warning: it is long. Split it."
    );
}

/// Verifies RQ-VER-001.
#[test]
fn renders_a_commit_and_a_line_of_its_message_by_its_short_hash() {
    let commit = CommitId::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    let line_three = Finding::refusal(Location::commit_line(&commit, line(3)), "bad", "Fix it");
    let whole = Finding::refusal(Location::commit(&commit), "bad", "Fix it");
    assert_eq!(
        line_three.render("x"),
        "commit 0123456789ab:3: x: bad. Fix it."
    );
    assert_eq!(whole.render("x"), "commit 0123456789ab: x: bad. Fix it.");
}

/// Verifies RQ-VER-001.
#[test]
fn orders_findings_by_path_then_line_with_the_whole_file_first() {
    let mut findings = [
        refusal("b.md", 1, "fourth"),
        refusal("a.md", 10, "third"),
        refusal("a.md", 9, "second"),
        Finding::refusal(Location::file("a.md"), "first", "Fix it"),
    ];
    findings.sort();
    let lines: Vec<String> = findings.iter().map(|f| f.location().to_string()).collect();
    assert_eq!(lines, ["a.md", "a.md:9", "a.md:10", "b.md:1"]);
}

/// Verifies RQ-VER-001.
#[test]
fn orders_files_before_commits() {
    let commit = CommitId::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    let mut locations = [Location::commit(&commit), Location::file("z.md")];
    locations.sort();
    assert_eq!(locations[0], Location::file("z.md"));
}

/// Verifies RQ-VER-001.
#[test]
fn prints_findings_sorted_and_without_repeats() {
    let findings = vec![
        refusal("b.md", 1, "second"),
        refusal("a.md", 10, "fourth"),
        refusal("a.md", 9, "third"),
        refusal("b.md", 1, "second"),
    ];
    let report = conclude("check-x", Conclusion::Judged(findings));
    assert_eq!(
        report.stdout,
        "a.md:9: check-x: third. Fix it.\na.md:10: check-x: fourth. Fix it.\nb.md:1: check-x: second. Fix it.\n"
    );
    assert_eq!(report.verdict, Verdict::Failed);
}

/// Verifies RQ-VER-001.
#[test]
fn passes_with_no_findings_and_prints_nothing() {
    let report = conclude("check-x", Conclusion::Judged(Vec::new()));
    assert_eq!(report.stdout, "");
    assert_eq!(report.verdict, Verdict::Passed);
}

/// Verifies RQ-VER-001.
#[test]
fn passes_when_every_finding_is_a_warning() {
    let warning = Finding::warning(Location::line("a", LineNumber::FIRST), "long", "Split it");
    let report = conclude("check-x", Conclusion::Judged(vec![warning]));
    assert_eq!(report.verdict, Verdict::Passed);
    assert_eq!(report.stdout, "a:1: check-x: warning: long. Split it.\n");
}

/// Verifies RQ-VER-001.
#[test]
fn reports_a_check_that_cannot_run_on_standard_error_with_exit_2() {
    let cannot_run = CannotRun::new("docs/X.md is missing", "Add it");
    let report = conclude("check-x", Conclusion::CannotRun(cannot_run));
    assert_eq!(
        report.stderr,
        "check-x: cannot run: docs/X.md is missing. Add it.\n"
    );
    assert_eq!(report.verdict.code(), 2);
}

/// Verifies RQ-VER-001.
#[test]
fn reports_a_skipped_check_with_exit_3() {
    let report = conclude(
        "check-x",
        Conclusion::Skipped("the list is not set".to_owned()),
    );
    assert_eq!(report.stdout, "check-x: SKIPPED: the list is not set.\n");
    assert_eq!(report.verdict.code(), 3);
}

/// Verifies RQ-VER-001.
#[test]
fn reads_back_every_verdict_from_its_exit_status() {
    for verdict in [
        Verdict::Passed,
        Verdict::Failed,
        Verdict::CannotRun,
        Verdict::Skipped,
    ] {
        assert_eq!(Verdict::from_code(i32::from(verdict.code())), Some(verdict));
    }
    assert_eq!(Verdict::from_code(4), None);
    assert_eq!(Verdict::from_code(-1), None);
}
