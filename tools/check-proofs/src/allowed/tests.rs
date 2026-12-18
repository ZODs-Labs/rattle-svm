use super::*;

fn tracked() -> BTreeSet<&'static str> {
    ["a/antt-project.json", "a/src/Lib.antt"]
        .into_iter()
        .collect()
}

fn rendered(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| f.render("check-proofs")).collect()
}

/// Verifies RQ-VER-048.
#[test]
fn allows_only_the_entries_it_names_for_the_files_it_names() {
    let text = "# A comment.\n\na/antt-project.json probe.chosen\na/src/Lib.antt chosen\n";
    let (allowances, findings) = Allowances::read("list.txt", text, &tracked());
    assert_eq!(findings, Vec::<Finding>::new());
    assert!(allowances.allows("a/antt-project.json", "probe.chosen"));
    assert!(allowances.allows("a/src/Lib.antt", "chosen"));
    assert!(!allowances.allows("a/src/Lib.antt", "probe.chosen"));
    assert!(!allowances.allows("b/src/Lib.antt", "chosen"));
}

/// Verifies RQ-VER-048.
#[test]
fn refuses_a_line_that_names_a_file_that_is_not_tracked() {
    let (allowances, findings) = Allowances::read("list.txt", "b/x.antt chosen\n", &tracked());
    assert!(!allowances.allows("b/x.antt", "chosen"));
    assert_eq!(
        rendered(&findings),
        [
            "list.txt:1: check-proofs: the line allows `chosen` in b/x.antt, which is not a tracked file. Remove the line, or name the file by its path from the repository's root."
        ]
    );
}

/// Verifies RQ-VER-048.
#[test]
fn refuses_a_line_without_an_entry() {
    for line in ["a/src/Lib.antt", "a/src/Lib.antt   "] {
        let (_, findings) = Allowances::read("list.txt", line, &tracked());
        assert_eq!(
            rendered(&findings),
            [
                "list.txt:1: check-proofs: the line is not a path, a space and what the list allows there. Write it as `<path> <entry>`."
            ],
            "{line:?}"
        );
    }
}
