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
fn refuses_commented_out_code_in_a_line_comment_with_what_to_do() {
    assert_eq!(
        judge("a.rs", "x();\n// let y = 2;\n"),
        [
            "a.rs:2: check-comments: a comment holds commented-out code. Delete it; the history keeps it."
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn reads_code_in_a_block_comment_as_no_commented_out_line() {
    assert_eq!(
        judge("a.rs", "x(); /* let y = 2; */\n"),
        Vec::<String>::new()
    );
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_comment_of_four_lines_at_its_first_line() {
    assert_eq!(
        judge("a.rs", "x();\n// a\n// b\n/* c\n d */\ny();\n"),
        [
            "a.rs:2: check-comments: a comment runs 4 lines, over 3. Shorten it, or move it to an ADR or to docs/ and name it there."
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn allows_three_comment_lines_and_breaks_a_run_at_a_blank_or_doc_line() {
    assert_eq!(
        judge("a.rs", "x();\n// a\n// b\n// c\n\n// d\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        judge("a.rs", "// a\n// b\n/// c\n// d\n// e\nfn f() {}\n"),
        Vec::<String>::new()
    );
}

/// Verifies RQ-VER-008.
#[test]
fn counts_no_comment_after_code_on_its_line_toward_a_run() {
    assert_eq!(
        judge("a.rs", "a(); // 1\nb(); // 2\nc(); // 3\nd(); // 4\n"),
        Vec::<String>::new()
    );
}

/// Verifies RQ-VER-008.
#[test]
fn allows_a_long_leading_block_that_holds_a_licence_notice() {
    let text = "// Copyright the authors\n// SPDX-License-Identifier: Apache-2.0\n//\n// More.\nfn a() {}\n";
    assert_eq!(judge("a.rs", text), Vec::<String>::new());
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_long_licence_block_that_follows_code() {
    let text = "fn a() {}\n// Copyright the authors\n// SPDX-License-Identifier: Apache-2.0\n//\n// More.\n";
    assert_eq!(judge("a.rs", text).len(), 1);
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
