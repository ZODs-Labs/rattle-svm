use super::*;

const MARKER: &str = concat!("FIX", "ME");

/// A file of each family with one line of code, then a one-line comment holding `body` on line 2.
fn one_line_comments(body: &str) -> Vec<(&'static str, String)> {
    vec![
        ("src/a.rs", format!("fn main() {{}}\n//{body}\n")),
        ("src/a.rt", format!("fn main() {{}}\n/*{body} */\n")),
        ("run.sh", format!("echo a\n#{body}\n")),
        ("tools/check-all", format!("#!/bin/sh\n#{body}\nexec x\n")),
        ("Cargo.toml", format!("a = 1\n#{body}\n")),
        ("ci.yml", format!("a: 1\n#{body}\n")),
        ("BUILD.bazel", format!("x = 1\n#{body}\n")),
        ("Containerfile", format!("FROM x\n#{body}\n")),
        ("A.antt", format!("x : ℕ\n--{body}\n")),
        ("B.antt", format!("x : ℕ\n{{-{body} -}}\n")),
        ("README.md", format!("text\n<!--{body} -->\n")),
        (
            "0001-x.patch",
            format!("Why.\n{body}\ndiff --git a/x b/x\n"),
        ),
    ]
}

/// A file of each family whose four lines 2 to 5 hold only a comment.
fn long_comments() -> Vec<(&'static str, &'static str)> {
    vec![
        ("a.rs", "x();\n// a\n// b\n// c\n// d\n"),
        ("a.rt", "x();\n/* a\nb\nc\nd */\n"),
        ("a.sh", "x\n# a\n# b\n# c\n# d\n"),
        ("a.toml", "x = 1\n# a\n# b\n# c\n# d\n"),
        ("a.yaml", "x: 1\n# a\n# b\n# c\n# d\n"),
        ("a.bzl", "x = 1\n# a\n# b\n# c\n# d\n"),
        ("Dockerfile", "FROM x\n# a\n# b\n# c\n# d\n"),
        ("a.antt", "x : ℕ\n-- a\n-- b\n{- c\nd -}\n"),
        ("a.md", "text\n<!-- a\nb\nc\nd -->\n"),
    ]
}

fn lines_of(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| f.location().to_string()).collect()
}

fn assert_one_finding_on_line_2(files: &[(&str, String)]) {
    for (path, text) in files {
        let findings = judge_file(path, text.as_bytes());
        assert_eq!(
            lines_of(&findings),
            [format!("{path}:2")],
            "{path}: {text:?}"
        );
    }
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_requirement_id_in_a_comment_of_every_syntax() {
    assert_one_finding_on_line_2(&one_line_comments(" see RQ-VER-008"));
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_marker_in_a_comment_of_every_syntax() {
    assert_one_finding_on_line_2(&one_line_comments(&format!(" {MARKER} later")));
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_date_in_a_comment_of_every_syntax() {
    assert_one_finding_on_line_2(&one_line_comments(" checked 18 December 2026"));
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_local_path_in_a_comment_of_every_syntax() {
    assert_one_finding_on_line_2(&one_line_comments(" see ~/notes"));
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_commented_out_code_in_a_line_comment_of_every_syntax_with_one() {
    let files: Vec<_> = one_line_comments(" let x = 1;")
        .into_iter()
        .filter(|(path, _)| !["src/a.rt", "B.antt", "README.md", "0001-x.patch"].contains(path))
        .collect();
    assert_eq!(files.len(), 8);
    assert_one_finding_on_line_2(&files);
}

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_comment_of_four_lines_in_every_syntax() {
    for (path, text) in long_comments() {
        let findings = judge_file(path, text.as_bytes());
        assert_eq!(lines_of(&findings), [format!("{path}:2")], "{path}");
    }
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
fn judges_only_ticket_ids_in_a_file_whose_comments_it_cannot_read() {
    let text = format!("# {MARKER} on 2026-12-18 in ~/x\n");
    assert_eq!(judge_file("a.py", text.as_bytes()), Vec::<Finding>::new());
}

/// Verifies RQ-VER-008.
#[test]
fn judges_nothing_in_a_binary_file() {
    let ticket = format!("M{}-{}", 0, 1);
    let contents = [b"\x89PNG\0".as_slice(), ticket.as_bytes()].concat();
    assert_eq!(judge_file("a.png", &contents), Vec::<Finding>::new());
}

/// Verifies RQ-VER-008.
#[test]
fn judges_a_patch_only_above_its_first_diff() {
    let ticket = format!("M{}-{}", 0, 1);
    let text = format!("Why.\n\ndiff --git a/x b/x\n+// {MARKER} {ticket} let x = 1;\n");
    assert_eq!(
        judge_file("0001-x.patch", text.as_bytes()),
        Vec::<Finding>::new()
    );
}

/// Verifies RQ-VER-008.
#[test]
fn judges_no_prose_of_a_patch_header_as_code_or_as_too_long() {
    let text = "Why the patch exists.\nIt moves a call;\nso the build runs.\nOne more line.\nAnd one more.\n";
    assert_eq!(
        judge_file("0001-x.patch", text.as_bytes()),
        Vec::<Finding>::new()
    );
}

/// Verifies RQ-VER-008.
#[test]
fn passes_clean_files_of_every_syntax() {
    for (path, text) in [
        (
            "a.rs",
            "//! Crate.\n\n/// Verifies RQ-VER-008.\n#[test]\nfn t() { let s = \"// not a comment\"; let r = r#\"/* x */\"#; let q = '\"'; }\nfn f<'a>(x: &'a str) {} // Why the order matters.\n/* a /* nested */ b */\n",
        ),
        (
            "a.sh",
            "#!/bin/sh\n# Why this runs first.\necho \"a # b\" $# ${#x}\n",
        ),
        (
            "Cargo.toml",
            "[package]\nname = \"a # b\"\n# Why this lint is on.\n",
        ),
        ("ci.yml", "run: echo it's # a reason\nurl: http://x/#y\n"),
        (
            "A.antt",
            "-- Verifies RQ-PLAT-002.\nx : ℕ\nx = 1 {- a {- b -} c -}\ns = \"-- no\"\n",
        ),
        (
            "README.md",
            "```\n<!-- let x = 1; -->\n```\n`<!-- no -->` <!-- Why. -->\n",
        ),
        ("Dockerfile", "FROM x\nRUN echo a # not a comment;\n"),
    ] {
        assert_eq!(
            judge_file(path, text.as_bytes()),
            Vec::<Finding>::new(),
            "{path}"
        );
    }
}
