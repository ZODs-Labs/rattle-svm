use std::collections::BTreeSet;

use super::*;

const PROJECT: &str = "a/antt-project.json";

fn judged(text: &str, axioms: &str, natives: &str) -> Vec<String> {
    let tracked: BTreeSet<&str> = [PROJECT].into_iter().collect();
    let (axioms, _) = Allowances::read("axioms.txt", axioms, &tracked);
    let (natives, _) = Allowances::read("natives.txt", natives, &tracked);
    let lists = Lists {
        axioms: &axioms,
        natives: &natives,
    };
    judge_project(PROJECT, text, lists)
        .unwrap()
        .iter()
        .map(|f| f.render("check-proofs"))
        .collect()
}

/// Verifies RQ-VER-048.
#[test]
fn passes_a_project_that_assumes_nothing() {
    let text = "{\"name\": \"p\", \"mounts\": {\"std\": \"/rattle/antt/lib\"}}";
    assert_eq!(judged(text, "", ""), Vec::<String>::new());
}

/// Verifies RQ-VER-048.
#[test]
fn refuses_an_axiom_that_no_list_allows() {
    let text = "{\"name\": \"trust\",\n\"axioms\": [\"trust.anything\"]}";
    assert_eq!(
        judged(text, "", ""),
        [
            "a/antt-project.json:2: check-proofs: `axioms` holds trust.anything, which tools/allowed-axioms.txt does not allow in this file. Prove it instead, or add `a/antt-project.json trust.anything` to tools/allowed-axioms.txt and say why in the commit."
        ]
    );
}

/// Verifies RQ-VER-048.
#[test]
fn refuses_a_native_extension_that_no_list_allows() {
    let text = "{\"native-extensions\": [\"nat\", \"string\"]}";
    let found = judged(text, "", "a/antt-project.json nat\n");
    assert_eq!(found.len(), 1);
    assert!(
        found[0].contains("holds string, which tools/allowed-native-extensions.txt"),
        "{found:?}"
    );
}

/// Verifies RQ-VER-048.
#[test]
fn passes_the_entries_its_lists_allow_for_this_file() {
    let text = "{\"axioms\": [\"probe.chosen\"], \"native-extensions\": [\"nat\"]}";
    let found = judged(
        text,
        "a/antt-project.json probe.chosen\n",
        "a/antt-project.json nat\n",
    );
    assert_eq!(found, Vec::<String>::new());
}

/// Verifies RQ-VER-048.
#[test]
fn refuses_an_allowance_written_for_the_other_list() {
    let text = "{\"axioms\": [\"nat\"]}";
    assert_eq!(judged(text, "", "a/antt-project.json nat\n").len(), 1);
}

/// Verifies RQ-VER-048.
#[test]
fn refuses_a_key_that_is_not_a_list_of_names() {
    for text in [
        "{\"axioms\": \"x\"}",
        "{\"native-extensions\": [1]}",
        "{\"axioms\": [[\"x\"]]}",
    ] {
        let found = judged(text, "", "");
        assert_eq!(found.len(), 1, "{text}");
        assert!(
            found[0].contains("is not a list of names in quotes"),
            "{found:?}"
        );
    }
}

/// Verifies RQ-VER-048.
#[test]
fn reads_a_key_written_with_escapes_as_the_key_it_spells() {
    let text = "{\"\\u0061xioms\": [\"x\"]}";
    assert_eq!(judged(text, "", "").len(), 1);
}

/// Verifies RQ-VER-048.
#[test]
fn cannot_run_on_a_project_file_that_is_not_an_object() {
    let tracked: BTreeSet<&str> = BTreeSet::new();
    let (none, _) = Allowances::read("x", "", &tracked);
    let lists = Lists {
        axioms: &none,
        natives: &none,
    };
    for (text, problem) in [
        (
            "[]",
            "a/antt-project.json:1: the project file cannot be read: it is not a JSON object",
        ),
        (
            "{\n\"axioms\": [",
            "a/antt-project.json:2: the project file cannot be read: a value is expected here",
        ),
    ] {
        assert_eq!(
            judge_project(PROJECT, text, lists).unwrap_err().problem(),
            problem
        );
    }
}
