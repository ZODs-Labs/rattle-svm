use super::*;

/// Verifies RQ-VER-004, RQ-VER-005.
#[test]
fn tells_a_file_by_its_extension_whatever_its_case() {
    assert!(has_extension("spec/A.antt", "antt"));
    assert!(has_extension("src/LIB.RS", "rs"));
    assert!(!has_extension("src/lib.rs.orig", "rs"));
    assert!(!has_extension("Makefile", "rs"));
    assert!(!has_extension(".rs", "rs"));
}

/// Verifies RQ-VER-005, RQ-VER-008.
#[test]
fn finds_a_folder_of_tests_or_proofs_on_the_way_to_a_file() {
    assert!(is_in_tests_or_proofs("tools/x/tests/cli.rs"));
    assert!(is_in_tests_or_proofs("programs/a/proofs/deep/B.antt"));
    assert!(!is_in_tests_or_proofs("tools/x/src/tests.rs"));
    assert!(!is_in_tests_or_proofs("tests"));
    assert!(!is_in_tests_or_proofs("src/testsuite/a.rs"));
}
