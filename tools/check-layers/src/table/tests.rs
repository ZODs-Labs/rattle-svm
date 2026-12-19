use super::*;

const TABLE: &str = "# Architecture\n\n## The dependency rule\n\nProse first.\n\n| Folder | Layer | May import |\n|---|---|---|\n| `spec/` | trusted | Rattle logic |\n| `spec/solana/` | trusted | Rattle logic |\n| `theory/` | checked | `spec/`, Rattle logic |\n| `compiler/` | compiler | `spec/solana/`, Rattle MIR |\n| `tools/` | tools | nothing |\n\n## Next\n\n| Folder | Layer | May import |\n|---|---|---|\n| `late/` | x | nothing |\n";

/// The table with its row for `theory/` replaced by `row`, at line 11.
fn with_row(row: &str) -> String {
    TABLE.replace("| `theory/` | checked | `spec/`, Rattle logic |", row)
}

fn problem(text: &str) -> (usize, String) {
    let error = Layers::parse(text).unwrap_err();
    (error.line.get(), error.problem)
}

/// Verifies RQ-VER-002.
#[test]
fn finds_the_longest_folder_that_holds_a_path() {
    let layers = Layers::parse(TABLE).unwrap();
    assert_eq!(
        layers.row_of("spec/solana/Events.antt").unwrap().folder,
        "spec/solana/"
    );
    assert_eq!(
        layers.row_of("spec/machine/Step.antt").unwrap().folder,
        "spec/"
    );
    assert_eq!(layers.row_of("spec/").unwrap().folder, "spec/");
    assert_eq!(layers.row_of("spec").unwrap().folder, "spec/");
    assert_eq!(layers.row_of("specs/a.md"), None);
    assert_eq!(layers.row_of("late/a.md"), None);
}

/// Verifies RQ-VER-003.
#[test]
fn allows_an_import_of_its_own_row_or_of_a_row_it_names() {
    let layers = Layers::parse(TABLE).unwrap();
    let row = |path| layers.row_of(path).unwrap();
    assert!(Layers::allows(row("theory/"), row("theory/x/")));
    assert!(Layers::allows(row("theory/"), row("spec/")));
    assert!(Layers::allows(row("compiler/"), row("spec/solana/")));
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_an_import_the_table_does_not_list() {
    let layers = Layers::parse(TABLE).unwrap();
    let row = |path| layers.row_of(path).unwrap();
    assert!(!Layers::allows(row("compiler/"), row("spec/")));
    assert!(!Layers::allows(row("spec/"), row("theory/")));
    assert!(!Layers::allows(row("spec/"), row("spec/solana/")));
    assert!(!Layers::allows(row("tools/"), row("spec/")));
    assert!(!Layers::allows(row("theory/"), row("spec/solana/")));
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_a_file_without_the_heading() {
    let text = TABLE.replace("## The dependency rule", "## Dependencies");
    assert_eq!(
        problem(&text),
        (1, "there is no heading `## The dependency rule`".to_owned())
    );
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_a_heading_with_no_table_before_the_next_heading() {
    let text = "## The dependency rule\n\nProse.\n\n## Next\n\n| Folder | Layer | May import |\n";
    assert_eq!(
        problem(text).1,
        "there is no table under `## The dependency rule`"
    );
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_a_table_with_other_columns() {
    let text = TABLE.replacen(
        "| Folder | Layer | May import |",
        "| Folder | Layer | Imports |",
        1,
    );
    assert_eq!(
        problem(&text),
        (
            7,
            "the table's columns are not exactly Folder, Layer, May import".to_owned()
        )
    );
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_a_table_without_its_separator_row() {
    let text = TABLE.replacen("|---|---|---|\n", "", 1);
    assert_eq!(problem(&text).0, 8);
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_a_row_with_two_cells() {
    assert_eq!(
        problem(&with_row("| `theory/` | checked |")),
        (11, "the row does not have exactly three cells".to_owned())
    );
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_a_folder_that_does_not_end_in_a_slash() {
    assert_eq!(
        problem(&with_row("| `theory` | checked | nothing |")).1,
        "the folder `theory` is not a relative path ending in `/`"
    );
    assert!(Layers::parse(&with_row("| `/theory/` | checked | nothing |")).is_err());
    assert!(Layers::parse(&with_row("| `../theory/` | checked | nothing |")).is_err());
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_a_row_without_a_layer() {
    assert_eq!(
        problem(&with_row("| `theory/` |  | nothing |")).1,
        "the folder theory/ has no layer"
    );
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_a_folder_with_two_rows() {
    assert_eq!(
        problem(&with_row("| `spec/` | checked | nothing |")),
        (11, "the folder spec/ has a second row".to_owned())
    );
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_an_import_of_a_folder_with_no_row() {
    assert_eq!(
        problem(&with_row("| `theory/` | checked | `verify/` |")),
        (
            11,
            "theory/ may import verify/, which has no row".to_owned()
        )
    );
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_read_an_import_that_is_neither_a_folder_nor_a_part_of_rattle() {
    assert_eq!(
        problem(&with_row("| `theory/` | checked | `spec/`,Rattle logic |")).1,
        "``spec/`,Rattle logic` is neither a folder ending in `/` nor `Rattle <part>`"
    );
    assert!(Layers::parse(&with_row("| `theory/` | checked | Rattle |")).is_err());
    assert!(Layers::parse(&with_row("| `theory/` | checked |  |")).is_err());
}

/// Verifies RQ-VER-050.
#[test]
fn cannot_read_a_part_of_rattle_it_does_not_know() {
    assert_eq!(
        problem(&with_row("| `theory/` | checked | `spec/`, Rattle std |")),
        (
            11,
            "`Rattle std` names no part of Rattle; the parts are Rattle logic, Rattle MIR, Rattle core, Rattle AnTT library, Rattle bootstrap backend, Rattle bootstrap proof".to_owned()
        )
    );
}

/// Verifies RQ-VER-050.
#[test]
fn allows_a_rattle_path_only_in_a_part_its_row_names() {
    let layers = Layers::parse(TABLE).unwrap();
    let row = |path| layers.row_of(path).unwrap();
    assert!(Layers::allows_rattle(
        row("theory/"),
        "/rattle/rattle/logic/guarantees"
    ));
    assert!(Layers::allows_rattle(
        row("compiler/"),
        "/rattle/rattle/logic/semantics/language"
    ));
    assert!(!Layers::allows_rattle(
        row("compiler/"),
        "/rattle/rattle/logic/statements"
    ));
    assert!(!Layers::allows_rattle(row("tools/"), "/rattle/antt/lib"));
}
