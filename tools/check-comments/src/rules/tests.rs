use super::*;

/// Verifies RQ-VER-008.
#[test]
fn refuses_a_ticket_id_on_its_line_with_what_to_do() {
    let ticket = format!("M{}-{}", 0, 1);
    let text = format!("first\nas {ticket} says\n");
    let findings: Vec<String> = judge_ticket_ids("a.txt", &text)
        .iter()
        .map(|f| f.render("check-comments"))
        .collect();
    assert_eq!(
        findings,
        [format!(
            "a.txt:2: check-comments: the file holds the ticket ID {ticket}. Describe the work by what it does instead."
        )]
    );
}
