use super::*;

fn comments(text: &str) -> Vec<(usize, Kind, String)> {
    lex_antt(text)
        .comments
        .into_iter()
        .map(|c| (c.line.get(), c.kind, c.text))
        .collect()
}

/// Verifies RQ-VER-008.
#[test]
fn reads_antt_line_and_nested_block_comments() {
    let text =
        "x : ℕ -- c\na--b : ℕ\n{- one {- two -} still -} y\n(-- in parens)\ns = \"-- no {- no\"\n";
    assert_eq!(
        comments(text),
        [
            (1, Kind::Line, " c".to_owned()),
            (3, Kind::Block, " one {- two -} still ".to_owned()),
            (4, Kind::Line, " in parens)".to_owned()),
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn marks_antt_code_lines_but_not_comment_lines() {
    let lexed = lex_antt("-- a\nx = 1\n{- b\n-}\n");
    assert_eq!(
        lexed.code_lines.iter().map(|n| n.get()).collect::<Vec<_>>(),
        [2]
    );
}
