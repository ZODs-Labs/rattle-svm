use super::*;

const PROJECT: &str = "theory/trust/antt-project.json";
const LIB: &str = "theory/trust/src/Lib.antt";

fn tracked(path: &str, text: &str) -> Tracked {
    Tracked {
        path: path.to_owned(),
        text: Some(text.to_owned()),
    }
}

fn tree(axioms: &str, files: &[(&str, &str)]) -> Vec<Tracked> {
    let mut tree = vec![tracked(AXIOMS_LIST, axioms), tracked(NATIVES_LIST, "")];
    tree.extend(files.iter().map(|(path, text)| tracked(path, text)));
    tree
}

fn rendered(files: &[Tracked]) -> Vec<String> {
    let mut findings = judge(files).unwrap();
    findings.sort();
    findings.iter().map(|f| f.render(CHECK)).collect()
}

/// Verifies RQ-VER-048.
#[test]
fn refuses_an_allowed_axiom_that_proves_everything() {
    let files = tree(
        "",
        &[
            (
                PROJECT,
                "{\"name\": \"trust\", \"mounts\": {\"std\": \"/rattle/antt/lib\"}, \"axioms\": [\"trust.anything\"]}",
            ),
            (LIB, "axiom anything : ⊥\n"),
        ],
    );
    assert_eq!(
        rendered(&files),
        [
            "theory/trust/antt-project.json:1: check-proofs: `axioms` holds trust.anything, which tools/allowed-axioms.txt does not allow in this file. Prove it instead, or add `theory/trust/antt-project.json trust.anything` to tools/allowed-axioms.txt and say why in the commit."
        ]
    );
}

/// Verifies RQ-VER-048.
#[test]
fn passes_an_axiom_its_list_allows_in_both_files() {
    let list = format!("{PROJECT} trust.anything\n{LIB} anything\n");
    let files = tree(
        &list,
        &[
            (PROJECT, "{\"axioms\": [\"trust.anything\"]}"),
            (LIB, "axiom anything : ⊥\n"),
        ],
    );
    assert_eq!(rendered(&files), Vec::<String>::new());
}

/// Verifies RQ-VER-048.
#[test]
fn reads_no_file_but_project_files_and_the_lists() {
    assert!(!needs_text("theory/notes.md"));
    assert!(needs_text("x/antt-project.json"));
    assert!(!needs_text("x/old-antt-project.json"));
}

/// Verifies RQ-VER-048.
#[test]
fn cannot_run_without_either_list() {
    for missing in [AXIOMS_LIST, NATIVES_LIST] {
        let files: Vec<Tracked> = tree("", &[])
            .into_iter()
            .filter(|file| file.path != missing)
            .collect();
        assert_eq!(
            judge(&files).unwrap_err().problem(),
            format!("{missing} is not tracked")
        );
    }
}
