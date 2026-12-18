use super::*;

/// Verifies RQ-VER-008.
#[test]
fn reads_the_syntax_of_a_file_from_its_name() {
    for (path, syntax) in [
        ("tools/a/src/main.rs", Syntax::CLike),
        ("library/svm/src/lib.rt", Syntax::CLike),
        ("toolchain/build.sh", Syntax::Hash(HashStyle::Shell)),
        ("tools/Cargo.toml", Syntax::Hash(HashStyle::Toml)),
        ("tools/Cargo.lock", Syntax::Hash(HashStyle::Toml)),
        (".github/workflows/ci.yml", Syntax::Hash(HashStyle::Yaml)),
        ("a/BUILD.bazel", Syntax::Hash(HashStyle::Starlark)),
        ("a/defs.bzl", Syntax::Hash(HashStyle::Starlark)),
        (".bazelrc", Syntax::Hash(HashStyle::Starlark)),
        (
            "toolchain/Containerfile",
            Syntax::Hash(HashStyle::Container),
        ),
        (
            "toolchain/antt.Dockerfile",
            Syntax::Hash(HashStyle::Container),
        ),
        ("theory/src/A.antt", Syntax::Antt),
        ("docs/ARCHITECTURE.md", Syntax::Markdown),
        ("a/b.json", Syntax::Plain),
        (".gitignore", Syntax::Plain),
    ] {
        assert_eq!(Syntax::of(path, ""), syntax, "{path}");
    }
}

/// Verifies RQ-VER-008.
#[test]
fn reads_an_extensionless_script_as_shell_when_its_first_line_names_a_shell() {
    let shell = Syntax::Hash(HashStyle::Shell);
    assert_eq!(Syntax::of("tools/check-all", "#!/bin/sh\nexec x\n"), shell);
    assert_eq!(
        Syntax::of("tools/run", "#!/usr/bin/env -S bash -e\n"),
        shell
    );
    assert_eq!(
        Syntax::of("tools/run", "#!/usr/bin/env python3\n"),
        Syntax::Plain
    );
    assert_eq!(
        Syntax::of("tools/run", "no first line mark\n"),
        Syntax::Plain
    );
}
