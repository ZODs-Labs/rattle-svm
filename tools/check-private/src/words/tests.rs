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

/// Verifies RQ-VER-051.
#[test]
fn finds_an_entry_of_two_words_across_any_run_of_spaces_marks_or_line_breaks() {
    let words = list("zorblat quexil\n");
    for text in [
        "zorblat\nquexil",
        "zorblat  quexil",
        "zorblat\u{a0}quexil",
        "ZORBLAT-QUEXIL",
        "by zorblat -\r\n  quexil.",
        "zorblat_quexil",
        "(zorblat), quexil",
    ] {
        assert_eq!(numbers(words.found_in(text)), [1], "{text:?}");
    }
}

/// Verifies RQ-VER-051.
#[test]
fn finds_no_entry_of_two_words_joined_split_by_a_word_or_inside_a_longer_word() {
    let words = list("zorblat quexil\n");
    for text in [
        "zorblatquexil",
        "zorblat x quexil",
        "zorblat quexils",
        "xzorblat quexil",
        "zorblat",
        "quexil zorblat",
    ] {
        assert_eq!(
            numbers(words.found_in(text)),
            Vec::<usize>::new(),
            "{text:?}"
        );
    }
}

/// Verifies RQ-VER-051.
#[test]
fn matches_a_mark_inside_an_entry_as_any_run_of_other_characters() {
    let words = list("zor\u{2019}blat-quexil\n");
    for text in [
        "zor'blat quexil",
        "ZOR\u{2019}BLAT-\nQUEXIL",
        "zor blat.quexil",
    ] {
        assert_eq!(numbers(words.found_in(text)), [1], "{text:?}");
    }
    assert_eq!(
        numbers(words.found_in("zorblat quexil")),
        Vec::<usize>::new()
    );
}

/// Verifies RQ-VER-051.
#[test]
fn keeps_the_marks_before_and_after_an_entry_as_written() {
    let words = list("~/zorblat\nquexil/\n");
    assert_eq!(numbers(words.found_in("see ~/zorblat/x")), [1]);
    assert_eq!(
        numbers(words.found_in("see ~ zorblat or zorblat")),
        Vec::<usize>::new()
    );
    assert_eq!(numbers(words.found_in("see quexil/.")), [2]);
    assert_eq!(numbers(words.found_in("a/quexil/b")), Vec::<usize>::new());
    assert_eq!(numbers(words.found_in("quexil.")), Vec::<usize>::new());
}

/// Verifies RQ-VER-051.
#[test]
fn names_each_line_that_an_occurrence_starts_on_once() {
    let words = list("zorblat quexil\nquexil\n");
    let found = words.occurrences_in("one\nzorblat\nquexil zorblat quexil\n");
    let lines: Vec<(usize, usize)> = (found.into_iter())
        .map(|occurrence| (occurrence.line.get(), occurrence.word.get()))
        .collect();
    assert_eq!(lines, [(2, 1), (3, 1), (3, 2)]);
}

/// Verifies RQ-VER-051.
#[test]
fn masks_an_entry_of_two_words_across_its_marks() {
    let words = list("zorblat quexil\n");
    assert_eq!(words.mask("docs/Zorblat-Quexil.md"), "docs/[word 1].md");
}
