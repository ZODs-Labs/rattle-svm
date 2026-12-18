use super::*;

fn ids(texts: &[&str], kind: IdKind) -> Vec<Id> {
    texts.iter().map(|t| Id::parse(t, kind).unwrap()).collect()
}

/// Verifies RQ-VER-006.
#[test]
fn reads_each_kind_of_id_in_its_exact_form() {
    assert!(Id::parse("RQ-VER-001", IdKind::Requirement).is_some());
    assert!(Id::parse("RQ-PLAT-120", IdKind::Requirement).is_some());
    assert!(Id::parse("HZ-1", IdKind::Hazard).is_some());
    assert!(Id::parse("HZ-12", IdKind::Hazard).is_some());
    assert!(Id::parse("ADR-0004", IdKind::Adr).is_some());
    assert!(Id::parse("DEV-001", IdKind::Deviation).is_some());
    assert!(Id::parse("NC-010", IdKind::Nonconformance).is_some());
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_ids_that_break_their_form() {
    for (text, kind) in [
        ("RQ-VER-01", IdKind::Requirement),
        ("RQ-VER-0001", IdKind::Requirement),
        ("RQ-VER-000", IdKind::Requirement),
        ("RQ-FOO-001", IdKind::Requirement),
        ("RQ-ver-001", IdKind::Requirement),
        ("HZ-0", IdKind::Hazard),
        ("HZ-01", IdKind::Hazard),
        ("HZ-", IdKind::Hazard),
        ("ADR-004", IdKind::Adr),
        ("DEV-1", IdKind::Deviation),
        ("NC-000", IdKind::Nonconformance),
        ("HZ-1", IdKind::Requirement),
    ] {
        assert_eq!(Id::parse(text, kind), None, "{text}");
    }
}

/// Verifies RQ-VER-006.
#[test]
fn reads_a_list_separated_by_a_comma_and_a_space() {
    assert_eq!(
        parse_list("HZ-1, HZ-6", IdKind::Hazard),
        Ok(ids(&["HZ-1", "HZ-6"], IdKind::Hazard))
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_list_that_is_empty_badly_separated_or_repeated() {
    assert_eq!(parse_list("", IdKind::Hazard), Err(ListError::Empty));
    assert_eq!(
        parse_list("HZ-1,HZ-6", IdKind::Hazard),
        Err(ListError::NotAnId("HZ-1,HZ-6".to_owned()))
    );
    assert_eq!(
        parse_list("HZ-1, HZ-1", IdKind::Hazard),
        Err(ListError::Repeated("HZ-1".to_owned()))
    );
    assert_eq!(
        parse_list("HZ-1, ", IdKind::Hazard),
        Err(ListError::NotAnId(String::new()))
    );
}

/// Verifies RQ-VER-008.
#[test]
fn finds_requirement_mentions_well_formed_or_not_at_word_boundaries() {
    let text = "see RQ-VER-001 and RQ-X-1, not XRQ-VER-001 or RQ-VER-001b or RQ-";
    assert_eq!(requirement_mentions(text), ["RQ-VER-001", "RQ-X-1"]);
}

/// Verifies RQ-VER-008.
#[test]
fn finds_no_mention_in_text_without_one() {
    assert_eq!(
        requirement_mentions("RQ- RQ-VER RQ-VER- rq-ver-001"),
        Vec::<&str>::new()
    );
}

/// Verifies RQ-VER-005.
#[test]
fn reads_a_verifies_line_with_one_or_more_requirements() {
    assert_eq!(
        parse_verifies(" Verifies RQ-VER-003, RQ-VER-004."),
        Some(ids(&["RQ-VER-003", "RQ-VER-004"], IdKind::Requirement))
    );
}

/// Verifies RQ-VER-005.
#[test]
fn refuses_a_verifies_line_without_its_full_stop_or_with_a_bad_id() {
    assert_eq!(parse_verifies("Verifies RQ-VER-003"), None);
    assert_eq!(parse_verifies("Verifies RQ-VER-3."), None);
    assert_eq!(parse_verifies("verifies RQ-VER-003."), None);
    assert_eq!(parse_verifies("Verifies."), None);
}

/// Verifies RQ-VER-006.
#[test]
fn gives_the_digits_of_an_adr_for_its_file_name() {
    assert_eq!(Id::parse("ADR-0012", IdKind::Adr).unwrap().number(), "0012");
}
