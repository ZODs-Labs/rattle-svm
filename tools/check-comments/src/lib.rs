//! Refuses ticket IDs in any tracked text file.
//!
//! A binary file, one that holds a NUL byte, is not judged.

mod rules;
mod scan;

use check::Finding;

/// The name this check reports under.
pub const CHECK: &str = "check-comments";

/// The findings on one tracked file, given its path from the repository's root and its content.
#[must_use]
pub fn judge_file(path: &str, contents: &[u8]) -> Vec<Finding> {
    if contents.contains(&0) {
        return Vec::new();
    }
    rules::judge_ticket_ids(path, &String::from_utf8_lossy(contents))
}

#[cfg(test)]
mod tests;
