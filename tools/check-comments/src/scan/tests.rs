use super::*;

const TO_DO: &str = concat!("TO", "DO");
const FIX_ME: &str = concat!("FIX", "ME");
const TRIPLE_X: &str = concat!("XX", "X");
const HA_CK: &str = concat!("HA", "CK");

/// Verifies RQ-VER-008.
#[test]
fn finds_each_marker_as_a_whole_word() {
    let text = format!("{TO_DO}: a, ({FIX_ME}) {TRIPLE_X}. {HA_CK}");
    assert_eq!(markers(&text), [TO_DO, FIX_ME, TRIPLE_X, HA_CK]);
}

/// Verifies RQ-VER-008.
#[test]
fn finds_no_marker_inside_a_longer_word_or_in_lowercase() {
    let text = format!("{TO_DO}S {TRIPLE_X}X _{FIX_ME} hack todo {HA_CK}ED");
    assert_eq!(markers(&text), Vec::<&str>::new());
}

/// Verifies RQ-VER-008.
#[test]
fn finds_dates_in_each_written_form() {
    assert_eq!(dates("on 2026-12-18, then"), ["2026-12-18"]);
    assert_eq!(dates("2026-01-31T10:00"), ["2026-01-31"]);
    assert_eq!(dates("on 18 December 2026."), ["18 December 2026"]);
    assert_eq!(dates("on 1 May 2026"), ["1 May 2026"]);
    assert_eq!(dates("December 18, 2026"), ["December 18, 2026"]);
}

/// Verifies RQ-VER-008.
#[test]
fn finds_no_date_in_numbers_that_only_look_like_one() {
    for text in [
        "2026-13-01",
        "2026-12-32",
        "2026-00-10",
        "12026-12-18",
        "2026-12-180",
        "version 1.100.1",
        "May be",
        "December 2026",
        "32 December 2026",
        "123 December 2026",
        "18 December 20265",
        "December 18 2026",
        "Mayday 1, 2026",
        "18 Decembers 2026",
    ] {
        assert_eq!(dates(text), Vec::<String>::new(), "{text}");
    }
}

/// Verifies RQ-VER-008.
#[test]
fn finds_each_kind_of_local_path() {
    let start = concat!("/", "Users", "/");
    assert_eq!(local_paths(&format!("see {start}example/x")), [start]);
    assert_eq!(local_paths("see /home/example/x"), ["/home/"]);
    assert_eq!(local_paths("see ~/notes"), ["~/"]);
    assert_eq!(local_paths("see C:\\work and d:\\x"), ["C:\\", "d:\\"]);
}

/// Verifies RQ-VER-008.
#[test]
fn finds_no_local_path_in_a_repository_path_or_a_word_before_a_colon() {
    for text in ["see tools/check/src", "users/home", "a~b", "ab:\\x", "x:/y"] {
        assert_eq!(local_paths(text), Vec::<String>::new(), "{text}");
    }
}

/// Verifies RQ-VER-008.
#[test]
fn reads_commented_out_code_by_how_the_line_starts_or_ends() {
    for text in [
        " x = 1;",
        " if x {",
        " }",
        " let y = 2",
        " fn f()",
        " use std::fs",
        " pub struct S",
        " if ready",
        " return x",
        " #[test]",
        " } else",
    ] {
        assert!(is_code(text), "{text}");
    }
}

/// Verifies RQ-VER-008.
#[test]
fn reads_prose_as_no_code() {
    for text in [
        " Why the order matters.",
        " letters",
        " iffy",
        " returns early",
        "",
    ] {
        assert!(!is_code(text), "{text}");
    }
}

/// Verifies RQ-VER-008.
#[test]
fn finds_ticket_ids_with_an_optional_letter() {
    let text = format!("M{}-{} and M{}-{}b and (M{}-{})", 0, 1, 0, 1, 12, 345);
    assert_eq!(
        ticket_ids(&text),
        [
            format!("M{}-{}", 0, 1),
            format!("M{}-{}b", 0, 1),
            format!("M{}-{}", 12, 345)
        ]
    );
}

/// Verifies RQ-VER-008.
#[test]
fn finds_no_ticket_id_inside_a_longer_word() {
    let text = format!(
        "M{0}-{1}bc XM{0}-{1} M{0}-{1}_ M{0}- M-{1} m{0}-{1} M{0}{1}",
        0, 1
    );
    assert_eq!(ticket_ids(&text), Vec::<&str>::new());
}
