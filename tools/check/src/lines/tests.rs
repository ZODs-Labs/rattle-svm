use super::*;

/// Verifies RQ-VER-001.
#[test]
fn numbers_lines_from_one() {
    assert_eq!(LineNumber::at_index(0), LineNumber::FIRST);
    assert_eq!(LineNumber::at_index(41).get(), 42);
    assert_eq!(LineNumber::at_index(41).to_string(), "42");
}

/// Verifies RQ-VER-001.
#[test]
fn orders_line_numbers_as_numbers() {
    assert!(LineNumber::at_index(9) < LineNumber::at_index(10));
}

/// Verifies RQ-VER-001.
#[test]
fn never_overflows_at_the_last_index() {
    assert_eq!(LineNumber::at_index(usize::MAX).get(), usize::MAX);
}
