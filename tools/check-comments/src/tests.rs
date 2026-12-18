use super::*;

fn lines_of(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| f.location().to_string()).collect()
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_ticket_id_in_any_text_file_even_outside_comments() {
    let ticket = format!("M{}-{}", 0, 3);
    for path in ["a.json", ".gitignore", "a.rs", "a.md"] {
        let text = format!("first\n\"{ticket}\"\n");
        let findings = judge_file(path, text.as_bytes());
        assert_eq!(lines_of(&findings), [format!("{path}:2")], "{path}");
    }
}

/// Verifies RQ-VER-008.
#[test]
fn judges_nothing_in_a_binary_file() {
    let ticket = format!("M{}-{}", 0, 1);
    let contents = [b"\x89PNG\0".as_slice(), ticket.as_bytes()].concat();
    assert_eq!(judge_file("a.png", &contents), Vec::<Finding>::new());
}
