//! The tracked files as a check that reads only some of them sees them: every path, and the text
//! of each file that the check reads.

use crate::git::Repository;
use crate::report::CannotRun;

/// A tracked file: its path, and its text if the check reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tracked {
    /// The path from the repository's root.
    pub path: String,
    /// The text, for the files the check reads.
    pub text: Option<String>,
}

/// Every file of HEAD's tree, in git's order, with the text of each one for which `needs_text`
/// holds, read as UTF-8 with any invalid bytes replaced.
///
/// # Errors
/// When git fails, or a file to be read is over [`MAX_FILE_BYTES`](crate::git::MAX_FILE_BYTES).
pub fn read_tracked(
    repository: &Repository,
    needs_text: fn(&str) -> bool,
) -> Result<Vec<Tracked>, CannotRun> {
    let mut files = Vec::new();
    for file in repository.tracked_files()? {
        let text = if needs_text(&file.path) {
            Some(String::from_utf8_lossy(&repository.read(&file)?).into_owned())
        } else {
            None
        };
        files.push(Tracked {
            path: file.path,
            text,
        });
    }
    Ok(files)
}

/// The text of the tracked file at `path`.
///
/// # Errors
/// The error that `missing` gives, when no file has that path or its text was not read.
pub fn text_of<'a>(
    files: &'a [Tracked],
    path: &str,
    missing: impl FnOnce() -> CannotRun,
) -> Result<&'a str, CannotRun> {
    files
        .iter()
        .find(|file| file.path == path)
        .and_then(|file| file.text.as_deref())
        .ok_or_else(missing)
}

#[cfg(test)]
mod tests;
