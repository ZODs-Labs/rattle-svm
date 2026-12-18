use super::*;

fn comments(text: &str) -> Vec<(usize, String)> {
    lex_markdown(text)
        .comments
        .into_iter()
        .map(|c| (c.line.get(), c.text))
        .collect()
}

/// Verifies RQ-VER-008.
#[test]
fn reads_html_comments_outside_code_spans_and_across_lines() {
    let text = "<!-- a -->\ntext `<!-- no -->` <!-- b\nc --> d\n";
    assert_eq!(
        comments(text),
        [
            (1, " a ".to_owned()),
            (2, " b".to_owned()),
            (3, "c ".to_owned())
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn reads_no_comment_inside_a_fenced_block() {
    let text = "```\n<!-- fenced -->\n```\n~~~~\n```\n<!-- still fenced -->\n~~~~\n";
    assert_eq!(comments(text), []);
}

/// Verifies RQ-VER-008.
#[test]
fn reads_a_line_with_an_unclosed_code_span_as_text() {
    assert_eq!(comments("a ` b <!-- c -->\n"), [(1, " c ".to_owned())]);
}
