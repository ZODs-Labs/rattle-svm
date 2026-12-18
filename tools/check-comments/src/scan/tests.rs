use super::*;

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
