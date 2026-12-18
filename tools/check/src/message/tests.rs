use super::*;

/// Verifies RQ-VER-007.
#[test]
fn reads_the_first_line_as_the_subject() {
    assert_eq!(
        Message::read("feat(a): b\n\nWhy.\n").subject,
        Line {
            number: LineNumber::FIRST,
            text: "feat(a): b"
        }
    );
}

/// Verifies RQ-VER-007.
#[test]
fn reads_an_empty_message_as_an_empty_subject() {
    assert_eq!(
        Message::read("").subject,
        Line {
            number: LineNumber::FIRST,
            text: ""
        }
    );
}
