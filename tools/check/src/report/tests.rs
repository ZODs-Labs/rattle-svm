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
