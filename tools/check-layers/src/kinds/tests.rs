use super::*;

/// Verifies RQ-VER-004.
#[test]
fn names_rattle_and_bazel_files_in_any_case() {
    assert_eq!(
        unread_kind("programs/swap/src/main.rt"),
        Some("a Rattle file")
    );
    assert_eq!(
        unread_kind("programs/swap/src/MAIN.RT"),
        Some("a Rattle file")
    );
    for path in [
        "BUILD",
        "a/BUILD.bazel",
        "WORKSPACE",
        "WORKSPACE.bazel",
        "WORKSPACE.bzlmod",
        "MODULE.bazel",
        "MODULE.bazel.lock",
        ".bazelrc",
        "a/.bazelversion",
        "a/defs.bzl",
    ] {
        assert_eq!(unread_kind(path), Some("a Bazel file"), "{path}");
    }
}

/// Verifies RQ-VER-004.
#[test]
fn names_no_kind_for_files_whose_imports_are_read_elsewhere_or_that_have_none() {
    for path in [
        "a/main.rs",
        "a/x.antt",
        "README.md",
        "a/BUILDING.md",
        "a/rt",
        "a/x.rtf",
    ] {
        assert_eq!(unread_kind(path), None, "{path}");
    }
}
