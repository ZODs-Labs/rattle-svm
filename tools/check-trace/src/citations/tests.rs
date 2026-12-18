use super::*;

fn verifiers(path: &str, text: &str) -> Vec<String> {
    let (citations, findings) = read_citations(path, text);
    assert_eq!(findings, Vec::<Finding>::new());
    citations
        .iter()
        .map(|c| format!("{} {} {}", c.requirement, c.verifier, c.line))
        .collect()
}

fn problems(path: &str, text: &str) -> Vec<String> {
    let (citations, findings) = read_citations(path, text);
    assert_eq!(citations, Vec::<Citation>::new());
    findings.iter().map(|f| f.render("check-trace")).collect()
}

/// Verifies RQ-VER-005.
#[test]
fn ties_a_verifies_line_to_the_rust_test_below_it() {
    let text =
        "use super::*;\n\n/// Verifies RQ-VER-005, RQ-VER-006.\n#[test]\nfn reads_a_row() {\n}\n";
    assert_eq!(
        verifiers("tools/x/src/tests.rs", text),
        [
            "RQ-VER-005 tools/x/src/tests.rs::reads_a_row 3",
            "RQ-VER-006 tools/x/src/tests.rs::reads_a_row 3"
        ]
    );
}

/// Verifies RQ-VER-005.
#[test]
fn ties_a_verifies_line_across_other_attributes() {
    let text = "    /// Verifies RQ-VER-005.\n    #[test]\n    #[should_panic(expected = \"slow\")]\n    pub fn runs_slowly() {}\n";
    assert_eq!(verifiers("a.rs", text), ["RQ-VER-005 a.rs::runs_slowly 1"]);
}

/// Verifies RQ-VER-049.
#[test]
fn refuses_a_verifies_line_above_an_ignored_test() {
    for ignore in ["#[ignore]", "#[ignore = \"slow\"]"] {
        let text = format!("/// Verifies RQ-PLAT-011.\n#[test]\n{ignore}\nfn never_runs() {{}}\n");
        assert_eq!(
            problems("verify/runner/src/tests.rs", &text),
            [
                "verify/runner/src/tests.rs:1: check-trace: the Verifies line stands above a test marked #[ignore], which never runs. Let the test run, or cite the requirement from a test that does."
            ],
            "{ignore}"
        );
    }
}

/// Verifies RQ-VER-049.
#[test]
fn ties_a_verifies_line_to_the_shell_check_below_it() {
    let text = "# Verifies RQ-VER-055.\ncheck \"a forged checker is refused\" refuses \"differs\" \"$run_antt\"\n";
    assert_eq!(
        verifiers("toolchain/tests/run-antt.sh", text),
        ["RQ-VER-055 toolchain/tests/run-antt.sh::a forged checker is refused 1"]
    );
}

/// Verifies RQ-VER-049.
#[test]
fn refuses_a_shell_verifies_line_above_no_check_or_outside_tests() {
    assert_eq!(
        problems("toolchain/tests/a.sh", "# Verifies RQ-VER-055.\nrun_it\n"),
        [
            "toolchain/tests/a.sh:1: check-trace: the Verifies line is not directly above a `check \"<sentence>\"` line. Put it on the line above the check it cites."
        ]
    );
    assert_eq!(
        problems(
            "toolchain/run-antt.sh",
            "# Verifies RQ-VER-055.\ncheck \"x\" true\n"
        ),
        [
            "toolchain/run-antt.sh:1: check-trace: a Verifies line in a shell script stands outside a tests/ or proofs/ folder. Move the test into a tests/ folder."
        ]
    );
}

/// Verifies RQ-VER-005.
#[test]
fn ties_a_verifies_line_to_an_antt_definition_in_a_proofs_folder() {
    let text = "-- Verifies RQ-PLAT-002.\nswap_keeps_product {ℓ} : (a b : ℕ) → a ≡ b\nswap_keeps_product a b = refl\n";
    assert_eq!(
        verifiers("programs/pool/proofs/Swap.antt", text),
        ["RQ-PLAT-002 programs/pool/proofs/Swap.antt::swap_keeps_product 1"]
    );
    let abbrev = "-- Verifies RQ-PLAT-002.\nabbrev pub room : ℕ\n";
    assert_eq!(
        verifiers("x/tests/Room.antt", abbrev),
        ["RQ-PLAT-002 x/tests/Room.antt::room 1"]
    );
}

/// Verifies RQ-VER-005.
#[test]
fn reads_no_citation_from_markdown_or_from_prose_that_names_verifies() {
    assert_eq!(
        verifiers("docs/STANDARD.md", "/// Verifies RQ-VER-003.\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        verifiers("a.rs", "/// Verifies that the row reads.\nfn f() {}\n"),
        Vec::<String>::new()
    );
}

/// Verifies RQ-VER-005.
#[test]
fn refuses_a_verifies_line_above_a_function_not_marked_test() {
    assert_eq!(
        problems("a.rs", "/// Verifies RQ-VER-005.\nfn helper() {}\n"),
        [
            "a.rs:1: check-trace: the Verifies line is not directly above a function marked #[test]. Put it on the line above the test's attributes."
        ]
    );
}

/// Verifies RQ-VER-005.
#[test]
fn refuses_a_verifies_line_with_other_text_between_it_and_its_test() {
    assert_eq!(
        problems(
            "a.rs",
            "/// Verifies RQ-VER-005.\n/// More words.\n#[test]\nfn t() {}\n"
        )
        .len(),
        1
    );
    assert_eq!(
        problems(
            "a.rs",
            "/// Verifies RQ-VER-005.\n#[test]\nconst X: u8 = 1;\n"
        )
        .len(),
        1
    );
    assert_eq!(problems("a.rs", "/// Verifies RQ-VER-005.\n").len(), 1);
}

/// Verifies RQ-VER-005.
#[test]
fn refuses_a_verifies_line_out_of_form() {
    assert_eq!(
        problems("a.rs", "/// Verifies RQ-VER-5.\n#[test]\nfn t() {}\n"),
        [
            "a.rs:1: check-trace: the Verifies line is not of the form `Verifies RQ-<AREA>-<NNN>.`. Name each requirement by its ID, separated by a comma and a space, and end with a full stop."
        ]
    );
}

/// Verifies RQ-VER-005.
#[test]
fn refuses_an_antt_verifies_line_outside_tests_and_proofs() {
    assert_eq!(
        problems(
            "spec/solana/Events.antt",
            "-- Verifies RQ-PLAT-002.\nlog : ℕ\n"
        ),
        [
            "spec/solana/Events.antt:1: check-trace: a Verifies line in AnTT stands outside a tests/ or proofs/ folder. Move the proof into a tests/ or proofs/ folder."
        ]
    );
}

/// Verifies RQ-VER-005.
#[test]
fn refuses_an_antt_verifies_line_above_no_definition() {
    assert_eq!(
        problems("x/proofs/A.antt", "-- Verifies RQ-PLAT-002.\n\nlog : ℕ\n").len(),
        1
    );
}

/// Verifies RQ-VER-005.
#[test]
fn refuses_a_verifies_line_in_a_file_type_it_cannot_read() {
    assert_eq!(
        problems("verify/run.py", "# Verifies RQ-VER-018.\n"),
        [
            "verify/run.py:1: check-trace: check-trace cannot read a Verifies line in this kind of file or comment. Cite requirements from a `///` line above a Rust test, a `--` line above an AnTT proof, or a `#` line above a shell test's `check` line."
        ]
    );
    assert_eq!(
        problems("a.rs", "// Verifies RQ-VER-005.\n#[test]\nfn t() {}\n").len(),
        1
    );
}
