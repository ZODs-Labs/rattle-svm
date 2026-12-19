//! Reads a folder of serialization vectors, entry by entry in the byte order of their names, and
//! reads each entry into a case or refuses it. `read-vectors` and `write-cases` both read this way.

use crate::case::Case;
use crate::decode::read_case;
use crate::refusal::Refusal;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// More than 300 times the largest vector at the pin, 166,732 bytes, and small enough to read whole.
const MOST_VECTOR_BYTES: u64 = 64 * 1024 * 1024;

/// One entry of a folder of vectors, and what the reader made of it.
#[derive(Debug)]
pub struct Entry {
    /// The entry's file name, made printable.
    pub name: String,
    /// Its case, or why it was refused.
    pub read: Result<Case, EntryRefusal>,
}

/// Reads every entry of `folder`, in the byte order of their names.
///
/// # Errors
/// When the folder cannot be listed.
pub fn read_folder(folder: &Path) -> Result<Vec<Entry>, FolderError> {
    let listing_error = |error| FolderError {
        folder: folder.to_path_buf(),
        error,
    };
    let mut names = Vec::new();
    for entry in fs::read_dir(folder).map_err(listing_error)? {
        names.push(entry.map_err(listing_error)?.file_name());
    }
    names.sort();
    Ok(names
        .into_iter()
        .map(|name| Entry {
            read: read_entry(&folder.join(&name)),
            name: name.to_string_lossy().into_owned(),
        })
        .collect())
}

fn read_entry(path: &Path) -> Result<Case, EntryRefusal> {
    let metadata = fs::symlink_metadata(path).map_err(EntryRefusal::Unreadable)?;
    if !metadata.is_file() {
        return Err(EntryRefusal::NotAFile);
    }
    if path.extension().is_none_or(|extension| extension != "fix") {
        return Err(EntryRefusal::NotAVectorName);
    }
    if metadata.len() > MOST_VECTOR_BYTES {
        return Err(EntryRefusal::TooLarge(metadata.len()));
    }
    let bytes = fs::read(path).map_err(EntryRefusal::Unreadable)?;
    read_case(&bytes).map_err(EntryRefusal::Case)
}

/// Why an entry of a folder was not read as a case.
#[derive(Debug)]
pub enum EntryRefusal {
    /// A folder, a link or a special file.
    NotAFile,
    /// A name that does not end in `.fix`.
    NotAVectorName,
    /// More bytes than a vector may have.
    TooLarge(u64),
    /// The entry could not be read.
    Unreadable(io::Error),
    /// The bytes are no serialization vector that a case can be made of.
    Case(Refusal),
}

impl EntryRefusal {
    /// A short name for the kind of refusal, the same for every entry refused this way.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::NotAFile => "not a regular file",
            Self::NotAVectorName => "a name without .fix",
            Self::TooLarge(_) => "too large",
            Self::Unreadable(_) => "unreadable",
            Self::Case(refusal) => refusal.kind(),
        }
    }
}

impl fmt::Display for EntryRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAFile => write!(
                f,
                "not a regular file; a vector is a file, never a folder or a link"
            ),
            Self::NotAVectorName => {
                write!(f, "its name does not end in .fix, as every vector's does")
            }
            Self::TooLarge(bytes) => {
                write!(
                    f,
                    "{bytes} bytes, more than the {MOST_VECTOR_BYTES} a vector may have"
                )
            }
            Self::Unreadable(error) => write!(f, "cannot be read: {error}"),
            Self::Case(refusal) => write!(f, "{refusal}"),
        }
    }
}

/// A folder of vectors that cannot be listed.
#[derive(Debug)]
pub struct FolderError {
    folder: PathBuf,
    error: io::Error,
}

impl fmt::Display for FolderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot list {}: {}", self.folder.display(), self.error)
    }
}

impl std::error::Error for FolderError {}
