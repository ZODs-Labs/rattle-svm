use super::*;

fn numbers(found: Vec<LineNumber>) -> Vec<usize> {
    found.into_iter().map(LineNumber::get).collect()
}

fn list(text: &str) -> WordList {
    WordList::parse(text).unwrap()
}

/// Verifies RQ-VER-009.
#[test]
fn reads_one_trimmed_word_per_line_and_skips_comments_and_blank_lines() {
    let words = list("# a header\n\n  Zorblat  \n# another\nquexil grun\n");
    assert_eq!(numbers(words.found_in("zorblat")), [3]);
    assert_eq!(numbers(words.found_in("QUEXIL GRUN")), [5]);
    assert_eq!(numbers(words.found_in("header")), Vec::<usize>::new());
}

/// Verifies RQ-VER-009.
#[test]
fn refuses_a_list_with_no_word() {
    assert_eq!(WordList::parse(""), Err(NoWords));
    assert_eq!(WordList::parse("# only\n\n   \n# comments\n"), Err(NoWords));
}

/// Verifies RQ-VER-009.
#[test]
fn finds_a_word_whatever_its_case() {
    let words = list("zorblat\n");
    assert_eq!(numbers(words.found_in("A ZorBlat here")), [1]);
}

/// Verifies RQ-VER-009.
#[test]
fn finds_no_word_inside_a_longer_word_or_number() {
    let words = list("zorblat\n");
    for text in ["zorblats", "xzorblat", "zorblat2", "9zorblat", "zorblaté"] {
        assert_eq!(numbers(words.found_in(text)), Vec::<usize>::new(), "{text}");
    }
}

/// Verifies RQ-VER-009.
#[test]
fn finds_a_word_between_marks_that_are_not_letters_or_digits() {
    let words = list("zorblat\n");
    for text in [
        "zorblat",
        "a_zorblat_b",
        "(zorblat)",
        "x/zorblat.md",
        "-zorblat-",
        "zorblat\u{301}",
    ] {
        assert_eq!(numbers(words.found_in(text)), [1], "{text}");
    }
}

/// Verifies RQ-VER-009.
#[test]
fn tries_every_start_so_that_an_overlapping_match_is_found() {
    let words = list("a-a\n");
    assert_eq!(numbers(words.found_in("ba-a-a")), [1]);
}

/// Verifies RQ-VER-009.
#[test]
fn finds_a_word_with_letters_outside_ascii_in_any_case() {
    let words = list("Zürnquell\n");
    assert_eq!(numbers(words.found_in("ZÜRNQUELL")), [1]);
    assert_eq!(numbers(words.found_in("zürnquellen")), Vec::<usize>::new());
}

/// Verifies RQ-VER-009, RQ-VER-045.
#[test]
fn masks_each_word_with_its_line_in_the_list() {
    let words = list("zorblat\nquexil\n");
    assert_eq!(
        words.mask("docs/ZORBLAT-quexil.md"),
        "docs/[word 1]-[word 2].md"
    );
    assert_eq!(words.mask("docs/plain.md"), "docs/plain.md");
    assert_eq!(words.mask("é/zorblat/é"), "é/[word 1]/é");
}
