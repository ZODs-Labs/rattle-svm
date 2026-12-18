use super::*;

fn comments(text: &str, style: HashStyle) -> Vec<(usize, String)> {
    lex_hash(text, style)
        .comments
        .into_iter()
        .map(|c| (c.line.get(), c.text))
        .collect()
}

fn one(line: usize, text: &str) -> (usize, String) {
    (line, text.to_owned())
}

/// Verifies RQ-VER-008.
#[test]
fn reads_shell_comments_only_at_a_word_start_outside_quotes() {
    let text = "#!/bin/sh\n# real\necho \"a # b\" $# ${#x} 'c # d' \\# e; # trailing\nx=1;# after a semicolon\n";
    assert_eq!(
        comments(text, HashStyle::Shell),
        [
            one(2, " real"),
            one(3, " trailing"),
            one(4, " after a semicolon")
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn reads_no_shebang_as_a_comment_or_as_code() {
    let lexed = lex_hash("#!/bin/sh\n# a\n", HashStyle::Shell);
    assert_eq!(lexed.comments.len(), 1);
    assert_eq!(lexed.code_lines.first(), None);
}

/// Verifies RQ-VER-008.
#[test]
fn reads_toml_comments_outside_every_kind_of_string() {
    let text =
        "a = \"b # c\" # d\ne = '''\n# inside\n'''\nf = \"\"\"\n# inside\n\"\"\"\ng = 'h # i'\n";
    assert_eq!(comments(text, HashStyle::Toml), [one(1, " d")]);
}

/// Verifies RQ-VER-008.
#[test]
fn reads_yaml_comments_after_a_space_and_never_inside_a_word_or_quotes() {
    let text = "run: it's # c\nurl: a#b\n# whole\nq: 'x # y'\nr: \"x # y\"\n";
    assert_eq!(
        comments(text, HashStyle::Yaml),
        [one(1, " c"), one(3, " whole")]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn reads_starlark_comments_outside_strings() {
    let text = "x = \"a # b\"  # c\ny = '''\n# inside\n'''\n";
    assert_eq!(comments(text, HashStyle::Starlark), [one(1, " c")]);
}

/// Verifies RQ-VER-008.
#[test]
fn reads_container_comments_only_at_the_start_of_a_line() {
    let text = "# syntax\nRUN echo a # not\n  # indented\n";
    assert_eq!(
        comments(text, HashStyle::Container),
        [one(1, " syntax"), one(3, " indented")]
    );
}
