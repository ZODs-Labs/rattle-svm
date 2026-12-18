use super::*;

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
