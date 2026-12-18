use super::*;

fn snapshot(files: &[(&str, &str)]) -> Snapshot {
    let mut snapshot = Snapshot::default();
    for (path, text) in files {
        snapshot.add_file((*path).to_owned(), text.as_bytes());
    }
    snapshot
}

fn reached(files: &[(&str, &str)]) -> Vec<String> {
    reached_rust_files(&snapshot(files)).into_iter().collect()
}

/// Verifies RQ-VER-049.
#[test]
fn reaches_every_crate_root_and_every_module_a_reached_file_declares() {
    let files = [
        ("tools/x/Cargo.toml", ""),
        (
            "tools/x/src/lib.rs",
            "mod judge;\npub(crate) mod words;\n#[cfg(test)] mod tests;\n",
        ),
        ("tools/x/src/judge.rs", "#[cfg(test)]\nmod tests;\n"),
        ("tools/x/src/judge/tests.rs", ""),
        ("tools/x/src/words/mod.rs", "mod list;\n"),
        ("tools/x/src/words/list.rs", ""),
        ("tools/x/src/tests.rs", ""),
        ("tools/x/src/main.rs", ""),
        ("tools/x/src/bin/trace.rs", ""),
        ("tools/x/tests/cli.rs", ""),
        ("tools/x/build.rs", ""),
    ];
    assert_eq!(reached(&files).len(), files.len() - 1);
}

/// Verifies RQ-VER-049.
#[test]
fn reaches_no_file_that_no_module_declares() {
    let files = [
        ("verify/runner/Cargo.toml", ""),
        ("verify/runner/src/lib.rs", "pub mod run;\n"),
        ("verify/runner/src/run.rs", ""),
        (
            "verify/runner/src/orphan.rs",
            "/// Verifies.\n#[test]\nfn never_runs() {}\n",
        ),
        ("verify/runner/src/run/deep.rs", ""),
        ("loose/src/lib.rs", ""),
    ];
    assert_eq!(
        reached(&files),
        ["verify/runner/src/lib.rs", "verify/runner/src/run.rs"]
    );
}

/// Verifies RQ-VER-049.
#[test]
fn reads_a_mod_line_only_as_a_declaration() {
    for line in [
        "// mod x;",
        "/// mod x;",
        "mod x { }",
        "mod x::y;",
        "use mod_x;",
        "#[path = \"y.rs\"]",
    ] {
        assert_eq!(declared_module(line), None, "{line}");
    }
    assert_eq!(
        declared_module("  #[cfg(test)] #[allow(x)] pub(in crate::a) mod x ;"),
        Some("x")
    );
}
