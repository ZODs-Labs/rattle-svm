use super::*;

fn entries(text: &str) -> Vec<(usize, String, bool)> {
    assumed(text)
        .into_iter()
        .map(|found| (found.line.get(), found.entry, found.is_axiom))
        .collect()
}

fn one(line: usize, entry: &str, is_axiom: bool) -> (usize, String, bool) {
    (line, entry.to_owned(), is_axiom)
}

/// Verifies RQ-VER-048.
#[test]
fn finds_an_axiom_declaration_by_its_name() {
    assert_eq!(entries("axiom anything : ⊥\n"), [one(1, "anything", true)]);
}

/// Verifies RQ-VER-048.
#[test]
fn finds_an_axiom_whose_name_stands_on_the_next_line() {
    assert_eq!(
        entries("pub axiom\n  anything : ⊥\n"),
        [one(1, "anything", true)]
    );
}

/// Verifies RQ-VER-048.
#[test]
fn finds_named_and_bare_holes_and_probes() {
    assert_eq!(
        entries("a = ?gap\nb = (?)\nc = {! x !}\n"),
        [
            one(1, "?gap", false),
            one(2, "?", false),
            one(3, "{!", false)
        ]
    );
}

/// Verifies RQ-VER-048.
#[test]
fn reads_nothing_inside_comments_or_quoted_text() {
    let text = "-- axiom x ?y\n{- axiom z {- ?w -}\n still axiom v -}\nt = \"?q \\\" axiom r\" -- ?s\nu = «?odd name»\n";
    assert_eq!(entries(text), Vec::<(usize, String, bool)>::new());
}

/// Verifies RQ-VER-048.
#[test]
fn reads_dashes_inside_a_name_as_code() {
    assert_eq!(entries("a--b = axiom x : ⊥\n"), [one(1, "x", true)]);
}

/// Verifies RQ-VER-048.
#[test]
fn reads_a_question_mark_inside_a_name_as_no_hole() {
    assert_eq!(
        entries("is_zero? : ℕ → Bool\naxioms_of = 1\n"),
        Vec::<(usize, String, bool)>::new()
    );
}
