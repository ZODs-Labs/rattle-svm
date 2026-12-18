//! The kinds of file whose imports check-layers cannot read yet, and so refuses outright.

use check::paths::has_extension;

use crate::paths::file_name;

/// Names of the files Bazel reads.
const BAZEL_FILES: [&str; 9] = [
    "BUILD",
    "BUILD.bazel",
    "WORKSPACE",
    "WORKSPACE.bazel",
    "WORKSPACE.bzlmod",
    "MODULE.bazel",
    "MODULE.bazel.lock",
    ".bazelrc",
    ".bazelversion",
];

/// What the file at `path` is, if it is a Rattle or Bazel file, whose imports check-layers cannot read.
pub(crate) fn unread_kind(path: &str) -> Option<&'static str> {
    let name = file_name(path);
    if has_extension(path, "rt") {
        Some("a Rattle file")
    } else if has_extension(path, "bzl") || BAZEL_FILES.contains(&name) {
        Some("a Bazel file")
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
