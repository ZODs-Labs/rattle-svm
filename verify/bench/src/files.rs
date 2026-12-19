//! Reads the files the benchmark is given, each up to a size, so that a wrong path cannot exhaust
//! memory.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// The most bytes a file read here may hold.
pub const MOST_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// Why a file could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// The file system refused.
    Read {
        /// The file.
        path: PathBuf,
        /// The file system's reason.
        reason: String,
    },
    /// The file holds more than [`MOST_FILE_BYTES`].
    TooLarge(PathBuf),
    /// The file is not UTF-8 text.
    NotText(PathBuf),
}

/// The bytes of the file at `path`.
///
/// # Errors
/// [`FileError`] when it cannot be read or holds more than [`MOST_FILE_BYTES`].
pub fn read_file(path: &Path) -> Result<Vec<u8>, FileError> {
    let refused = |error: std::io::Error| FileError::Read {
        path: path.to_path_buf(),
        reason: error.to_string(),
    };
    let bytes = fs::metadata(path).map_err(refused)?.len();
    if bytes > MOST_FILE_BYTES {
        return Err(FileError::TooLarge(path.to_path_buf()));
    }
    fs::read(path).map_err(refused)
}

/// The text of the file at `path`.
///
/// # Errors
/// [`FileError`] as [`read_file`] gives it, or when the file is not UTF-8.
pub fn read_text(path: &Path) -> Result<String, FileError> {
    String::from_utf8(read_file(path)?).map_err(|_| FileError::NotText(path.to_path_buf()))
}

impl fmt::Display for FileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, reason } => {
                write!(formatter, "cannot read {}: {reason}", path.display())
            }
            Self::TooLarge(path) => write!(
                formatter,
                "{} holds more than the {MOST_FILE_BYTES} bytes the benchmark reads",
                path.display()
            ),
            Self::NotText(path) => write!(formatter, "{} is not UTF-8 text", path.display()),
        }
    }
}

impl std::error::Error for FileError {}
