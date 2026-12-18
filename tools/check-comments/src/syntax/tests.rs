use super::*;

/// Verifies RQ-VER-008.
#[test]
fn reads_the_syntax_of_a_file_from_its_name() {
    for (path, syntax) in [
        ("tools/a/src/main.rs", Syntax::CLike),
        ("library/svm/src/lib.rt", Syntax::CLike),
        ("a/b.json", Syntax::Plain),
        (".gitignore", Syntax::Plain),
    ] {
        assert_eq!(Syntax::of(path), syntax, "{path}");
    }
}
