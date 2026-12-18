use super::*;

fn comments(text: &str) -> Vec<(usize, Kind, String)> {
    lex_clike(text)
        .comments
        .into_iter()
        .map(|c| (c.line.get(), c.kind, c.text))
        .collect()
}

fn one(line: usize, kind: Kind, text: &str) -> (usize, Kind, String) {
    (line, kind, text.to_owned())
}

/// Verifies RQ-VER-008.
#[test]
fn tells_line_and_block_comments_from_doc_comments() {
    let text =
        "fn a() {} // b\n/// c\n//! d\n//// e\n/* f */\n/** g */\n/*! h */\n/**/\n/*** i */\n";
    assert_eq!(
        comments(text),
        [
            one(1, Kind::Line, " b"),
            one(2, Kind::Doc, " c"),
            one(3, Kind::Doc, " d"),
            one(4, Kind::Line, "// e"),
            one(5, Kind::Block, " f "),
            one(6, Kind::Doc, " g "),
            one(7, Kind::Doc, " h "),
            one(8, Kind::Block, ""),
            one(9, Kind::Block, "** i "),
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn reads_a_block_comment_line_by_line_and_nested() {
    let text = "x /* a\n /* b */ c\n */ y";
    assert_eq!(
        comments(text),
        [
            one(1, Kind::Block, " a"),
            one(2, Kind::Block, " /* b */ c"),
            one(3, Kind::Block, " ")
        ]
    );
    assert_eq!(
        lex_clike(text)
            .code_lines
            .iter()
            .map(|n| n.get())
            .collect::<Vec<_>>(),
        [1, 3]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn finds_no_comment_inside_strings_of_any_kind() {
    let text = "let a = \"// not \\\" /* x */\";\nlet b = r#\"/* x */ \"// \"#;\nlet c = b\"//\";\nlet d = br\"//\";\nlet e = c\"/*\";\n";
    assert_eq!(comments(text), []);
}

/// Verifies RQ-VER-008.
#[test]
fn reads_quote_characters_and_lifetimes_as_code() {
    let text = "let q = '\"'; let e = '\\''; let u = '\\u{22}';\nfn f<'a>(x: &'a str) -> u8 { b'\"' } // real\n";
    assert_eq!(comments(text), [one(2, Kind::Line, " real")]);
}

/// Verifies RQ-VER-008.
#[test]
fn reads_a_raw_identifier_as_code() {
    assert_eq!(
        comments("let r#match = 1; // c\n"),
        [one(1, Kind::Line, " c")]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn runs_an_unclosed_block_comment_to_the_end_of_the_file() {
    assert_eq!(
        comments("/* open\nstill"),
        [one(1, Kind::Block, " open"), one(2, Kind::Block, "still")]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn marks_the_lines_that_hold_code() {
    let lexed = lex_clike("a\n\n// c\nlet s = \"x\ny\";\n");
    assert_eq!(
        lexed.code_lines.iter().map(|n| n.get()).collect::<Vec<_>>(),
        [1, 4, 5]
    );
}
