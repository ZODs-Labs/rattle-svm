use super::*;

/// Verifies RQ-VER-007.
#[test]
fn reads_the_subject_the_body_and_the_trailer_block() {
    let message = Message::read("feat(a): b\n\nWhy.\nMore why.\n\nReq: RQ-VER-007\nHazard: HZ-1\n");
    assert_eq!(
        message.subject,
        Line {
            number: LineNumber::FIRST,
            text: "feat(a): b"
        }
    );
    assert_eq!(message.blank_lines_after_subject, LineCount::new(1));
    assert_eq!(message.body().len(), 1);
    let keys: Vec<_> = message
        .trailers()
        .iter()
        .map(|t| (t.key, t.value, t.line.get()))
        .collect();
    assert_eq!(keys, [("Req", "RQ-VER-007", 6), ("Hazard", "HZ-1", 7)]);
}

/// Verifies RQ-VER-007.
#[test]
fn reads_no_trailer_block_when_the_last_paragraph_holds_prose() {
    let message = Message::read("feat(a): b\n\nWhy.\n\nReq: RQ-VER-007\nand prose\n");
    assert_eq!(message.trailer_block(), None);
    assert_eq!(message.body().len(), 2);
    assert_eq!(message.trailers(), Vec::<Trailer<'_>>::new());
}

/// Verifies RQ-VER-007.
#[test]
fn counts_the_blank_lines_after_the_subject() {
    assert_eq!(Message::read("a\nb\n").blank_lines_after_subject.get(), 0);
    assert_eq!(
        Message::read("a\n\n\nb\n").blank_lines_after_subject.get(),
        2
    );
}

/// Verifies RQ-VER-007.
#[test]
fn reads_an_empty_message_as_an_empty_subject() {
    let message = Message::read("");
    assert_eq!(
        message.subject,
        Line {
            number: LineNumber::FIRST,
            text: ""
        }
    );
    assert_eq!(message.paragraphs, Vec::<Vec<Line<'_>>>::new());
}

/// Verifies RQ-VER-007.
#[test]
fn splits_only_lines_of_the_trailer_shape() {
    assert_eq!(
        split_trailer("Req: RQ-VER-007"),
        Some(("Req", "RQ-VER-007"))
    );
    assert_eq!(
        split_trailer("Co-Authored-By: x"),
        Some(("Co-Authored-By", "x"))
    );
    assert_eq!(split_trailer("Req:RQ-VER-007"), None);
    assert_eq!(split_trailer("Req: "), None);
    assert_eq!(split_trailer("two words: x"), None);
    assert_eq!(split_trailer("1x: y"), None);
}

/// Verifies RQ-VER-007.
#[test]
fn knows_the_five_trailer_keys_by_their_exact_names() {
    for key in TrailerKey::ALL {
        assert_eq!(TrailerKey::parse(key.name()), Some(key));
    }
    assert_eq!(TrailerKey::parse("req"), None);
    assert_eq!(TrailerKey::parse("Adr"), None);
}
