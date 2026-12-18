//! What a path from the repository's root says about its file: its extension, and whether it sits
//! in a folder of tests or proofs.

use std::path::Path;

/// Whether the file at `path` has the extension `extension`, ignoring case.
#[must_use]
pub fn has_extension(path: &str, extension: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}

/// Whether a folder on the way to the file, never the file's own name, is `tests` or `proofs`.
#[must_use]
pub fn is_in_tests_or_proofs(path: &str) -> bool {
    let mut folders = path.split('/').rev().skip(1);
    folders.any(|folder| folder == "tests" || folder == "proofs")
}

#[cfg(test)]
mod tests;
