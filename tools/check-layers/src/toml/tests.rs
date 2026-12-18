use super::*;

fn strings(text: &str) -> Vec<(String, String, usize)> {
    read_strings(text)
        .unwrap()
        .into_iter()
        .map(|entry| (entry.key.join("."), entry.text, entry.line.get()))
        .collect()
}

fn entry(key: &str, text: &str, line: usize) -> (String, String, usize) {
    (key.to_owned(), text.to_owned(), line)
}

/// Verifies RQ-VER-003.
#[test]
fn reads_strings_under_tables_dotted_keys_and_inline_tables() {
    let text = "# a manifest\n[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[dependencies]\ncheck = { path = \"../check\", version = \"1\" }\nother.path = '../other'\nplain = \"1.0\" # a version\n";
    assert_eq!(
        strings(text),
        [
            entry("package.name", "a", 3),
            entry("package.version", "0.1.0", 4),
            entry("dependencies.check.path", "../check", 7),
            entry("dependencies.check.version", "1", 7),
            entry("dependencies.other.path", "../other", 8),
            entry("dependencies.plain", "1.0", 9),
        ]
    );
}

/// Verifies RQ-VER-003.
#[test]
fn reads_arrays_over_several_lines_and_arrays_of_tables() {
    let text = "[workspace]\nmembers = [\n  \"check\", # the shared crate\n  'check-layers',\n]\n\n[[bin]]\nname = \"x\"\npath = \"src/x.rs\"\n";
    assert_eq!(
        strings(text),
        [
            entry("workspace.members", "check", 3),
            entry("workspace.members", "check-layers", 4),
            entry("bin.name", "x", 8),
            entry("bin.path", "src/x.rs", 9),
        ]
    );
}

/// Verifies RQ-VER-003.
#[test]
fn reads_quoted_keys_escapes_and_strings_of_several_lines() {
    let text = "[target.'cfg(unix)'.dependencies]\n\"a b\" = { path = \"x\\u0041\\\\y\" }\nnote = \"\"\"\nfirst\nsecond \\\n  third\"\"\"\nraw = '''\nC:\\path'''\nafter = \"z\"\n";
    assert_eq!(
        strings(text),
        [
            entry("target.cfg(unix).dependencies.a b.path", "xA\\y", 2),
            entry(
                "target.cfg(unix).dependencies.note",
                "first\nsecond third",
                3
            ),
            entry("target.cfg(unix).dependencies.raw", "C:\\path", 7),
            entry("target.cfg(unix).dependencies.after", "z", 9),
        ]
    );
}

/// Verifies RQ-VER-003.
#[test]
fn reads_and_drops_values_that_are_not_strings() {
    let text = "[package]\npublish = false\nedition = 2024\nwhen = 1979-05-27T07:32:00Z\nlist = [1, 2]\n[lints]\nworkspace = true\n";
    assert_eq!(strings(text), Vec::<(String, String, usize)>::new());
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_a_string_that_is_not_closed_and_says_where() {
    let error = read_strings("[a]\nb = \"open\nc = 1\n").unwrap_err();
    assert_eq!(
        (error.line.get(), error.problem.as_str()),
        (2, "a string is not closed on its line")
    );
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_text_after_a_value_on_its_line() {
    let error = read_strings("a = \"x\" b = \"y\"\n").unwrap_err();
    assert_eq!(
        (error.line.get(), error.problem.as_str()),
        (1, "there is more on the line after its value")
    );
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_a_header_that_is_not_closed() {
    assert_eq!(
        read_strings("[dependencies\nx = 1\n").unwrap_err().problem,
        "`]` is expected here"
    );
    assert_eq!(
        read_strings("[[bin]\n").unwrap_err().problem,
        "`]` is expected here"
    );
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_a_key_without_a_value() {
    assert_eq!(
        read_strings("a =\n").unwrap_err().problem,
        "a value is expected here"
    );
    assert_eq!(
        read_strings("= 1\n").unwrap_err().problem,
        "a key is expected here"
    );
    assert_eq!(
        read_strings("a = { b = \"c\"\n").unwrap_err().problem,
        "`}` is expected here"
    );
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_an_escape_toml_does_not_have() {
    let error = read_strings("a = \"\\q\"\n").unwrap_err();
    assert_eq!(error.problem, "a string holds an escape TOML does not have");
    assert!(read_strings("a = \"\\u00\"\n").is_err());
}
