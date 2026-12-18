use super::*;

/// Verifies RQ-VER-008.
#[test]
fn reads_every_line_of_prose_as_a_comment_numbered_from_one() {
    let lexed = lex_prose("why\n\nhow\n");
    let lines: Vec<_> = lexed
        .comments
        .iter()
        .map(|c| (c.line.get(), c.kind, c.text.as_str()))
        .collect();
    assert_eq!(
        lines,
        [
            (1, Kind::Prose, "why"),
            (2, Kind::Prose, ""),
            (3, Kind::Prose, "how")
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn records_a_comment_that_spans_lines_once_for_each_line() {
    let mut lexed = Lexed::default();
    lexed.comment(LineNumber::at_index(3), Kind::Block, " a\n b");
    let lines: Vec<_> = lexed
        .comments
        .iter()
        .map(|c| (c.line.get(), c.text.as_str()))
        .collect();
    assert_eq!(lines, [(4, " a"), (5, " b")]);
}
