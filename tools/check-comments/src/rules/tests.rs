use super::*;
use crate::lex::lex_clike;

const MARKER: &str = concat!("TO", "DO");

fn judge(path: &str, text: &str) -> Vec<String> {
    let mut findings = judge_comments(path, &lex_clike(text));
    findings.sort();
    findings
        .iter()
        .map(|f| f.render("check-comments"))
        .collect()
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_requirement_id_in_a_comment_with_what_to_do() {
    assert_eq!(
        judge("src/a.rs", "x(); // see RQ-VER-008\n"),
        [
            "src/a.rs:1: check-comments: a comment cites the requirement RQ-VER-008. Cite requirements only in the doc line of a test or proof and in commit trailers."
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_requirement_id_in_a_doc_comment_too() {
    assert_eq!(
        judge("src/a.rs", "/// Meets RQ-VER-008.\nfn a() {}\n").len(),
        1
    );
}

/// Verifies RQ-VER-008.
#[test]
fn allows_a_requirement_id_in_a_verifies_line() {
    assert_eq!(
        judge(
            "src/a.rs",
            "/// Verifies RQ-VER-008, RQ-VER-001.\nfn a() {}\n"
        ),
        Vec::<String>::new()
    );
}

/// Verifies RQ-VER-008.
#[test]
fn allows_a_requirement_id_in_any_comment_under_a_tests_or_proofs_folder() {
    assert_eq!(
        judge("tools/x/tests/a.rs", "// see RQ-VER-008\nx();\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        judge("programs/p/proofs/a.rs", "// see RQ-VER-008\nx();\n"),
        Vec::<String>::new()
    );
    assert_eq!(judge("tests.rs", "// see RQ-VER-008\nx();\n").len(), 1);
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_marker_with_what_to_do() {
    let text = format!("x(); // {MARKER} later\n");
    assert_eq!(
        judge("a.rs", &text),
        [format!(
            "a.rs:1: check-comments: a comment holds the marker {MARKER}. Record a nonconformance instead."
        )]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_date_with_what_to_do() {
    assert_eq!(
        judge("a.rs", "x(); // as of 2026-12-18\n"),
        [
            "a.rs:1: check-comments: a comment holds the date 2026-12-18. Leave dates to the history."
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_local_path_with_what_to_do() {
    assert_eq!(
        judge("a.rs", "x(); // see /home/example/x\n"),
        [
            "a.rs:1: check-comments: a comment holds a local path, starting /home/. Name the file from the repository's root, or leave the path out."
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn judges_a_doc_comment_only_for_requirement_ids() {
    let text = format!("/// {MARKER} on 2026-12-18 in /home/example, let x = 1;\nfn a() {{}}\n");
    assert_eq!(judge("a.rs", &text), Vec::<String>::new());
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_ticket_id_on_its_line_with_what_to_do() {
    let ticket = format!("M{}-{}", 0, 1);
    let text = format!("first\nas {ticket} says\n");
    let findings: Vec<String> = judge_ticket_ids("a.txt", &text)
        .iter()
        .map(|f| f.render("check-comments"))
        .collect();
    assert_eq!(
        findings,
        [format!(
            "a.txt:2: check-comments: the file holds the ticket ID {ticket}. Describe the work by what it does instead."
        )]
    );
}
