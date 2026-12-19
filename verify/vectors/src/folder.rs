//! Reads a folder of serialization vectors, entry by entry in the byte order of their names, and
//! reads each entry into a case or refuses it. `read-vectors` and `write-cases` both read this way,
//! so the reader refuses what the case format (`docs/seams/cases.md`) cannot state.

use crate::case::{Case, Feature};
use crate::decode::read_case;
use crate::refusal::Refusal;
use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// More than 300 times the largest vector at the pin, 166,732 bytes, and small enough to read whole.
const MOST_VECTOR_BYTES: u64 = 64 * 1024 * 1024;
/// The features that every case has on: the case format states no other address space.
const ADDRESS_SPACE: [Feature; 2] = [
    Feature::VirtualAddressSpaceAdjustments,
    Feature::AccountDataDirectMapping,
];

/// One entry of a folder of vectors, and what the reader made of it.
#[derive(Debug)]
pub struct Entry {
    /// The entry's file name, made printable.
    pub name: String,
    /// The vector, or why it was refused.
    pub read: Result<Vector, EntryRefusal>,
}

/// A serialization vector that the reader read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vector {
    pub(crate) stem: String,
    pub(crate) case: Case,
}

impl Vector {
    /// The vector's file name less `.fix`: ASCII letters, digits and `_`, never empty.
    #[must_use]
    pub fn stem(&self) -> &str {
        &self.stem
    }

    /// Its case.
    #[must_use]
    pub fn case(&self) -> &Case {
        &self.case
    }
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
            read: read_entry(&folder.join(&name), &name),
            name: name.to_string_lossy().into_owned(),
        })
        .collect())
}

fn read_entry(path: &Path, name: &OsStr) -> Result<Vector, EntryRefusal> {
    let metadata = fs::symlink_metadata(path).map_err(EntryRefusal::Unreadable)?;
    if !metadata.is_file() {
        return Err(EntryRefusal::NotAFile);
    }
    if path.extension().is_none_or(|extension| extension != "fix") {
        return Err(EntryRefusal::NotAVectorName);
    }
    let stem = module_stem(name).ok_or(EntryRefusal::NotAModuleName)?;
    if metadata.len() > MOST_VECTOR_BYTES {
        return Err(EntryRefusal::TooLarge(metadata.len()));
    }
    let bytes = fs::read(path).map_err(EntryRefusal::Unreadable)?;
    let case = read_case(&bytes).map_err(EntryRefusal::Case)?;
    Ok(Vector {
        stem,
        case: in_the_case_format(case)?,
    })
}

/// The file name less `.fix`, if a case module can be named for it.
fn module_stem(name: &OsStr) -> Option<String> {
    let stem = name.to_str()?.strip_suffix(".fix")?;
    let is_a_name = !stem.is_empty()
        && stem
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    is_a_name.then(|| stem.to_owned())
}

fn in_the_case_format(case: Case) -> Result<Case, EntryRefusal> {
    match ADDRESS_SPACE
        .into_iter()
        .find(|feature| !case.enables(*feature))
    {
        Some(feature) => Err(EntryRefusal::AddressSpaceFeatureOff(feature)),
        None => Ok(case),
    }
}

/// Why an entry of a folder was not read as a case.
#[derive(Debug)]
pub enum EntryRefusal {
    /// A folder, a link or a special file.
    NotAFile,
    /// A name that does not end in `.fix`.
    NotAVectorName,
    /// A name for which no case module can be named.
    NotAModuleName,
    /// More bytes than a vector may have.
    TooLarge(u64),
    /// The entry could not be read.
    Unreadable(io::Error),
    /// The bytes are no serialization vector that a case can be made of.
    Case(Refusal),
    /// The input has an address-space feature off, which no case can state.
    AddressSpaceFeatureOff(Feature),
}

impl EntryRefusal {
    /// A short name for the kind of refusal, the same for every entry refused this way.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::NotAFile => "not a regular file",
            Self::NotAVectorName => "a name without .fix",
            Self::NotAModuleName => "a name that no case module can have",
            Self::TooLarge(_) => "too large",
            Self::Unreadable(_) => "unreadable",
            Self::Case(refusal) => refusal.kind(),
            Self::AddressSpaceFeatureOff(_) => "an address-space feature off",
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
            Self::NotAModuleName => write!(
                f,
                "its name, less .fix, holds a character other than ASCII letters, digits and _, \
                 so no case module can be named for it"
            ),
            Self::TooLarge(bytes) => {
                write!(
                    f,
                    "{bytes} bytes, more than the {MOST_VECTOR_BYTES} a vector may have"
                )
            }
            Self::Unreadable(error) => write!(f, "cannot be read: {error}"),
            Self::Case(refusal) => write!(f, "{refusal}"),
            Self::AddressSpaceFeatureOff(feature) => write!(
                f,
                "{} is off; a case states only an input with {} and {} on, as every vector at \
                 the pin has",
                feature.name(),
                ADDRESS_SPACE[0].name(),
                ADDRESS_SPACE[1].name()
            ),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{account, case, key};

    /// Verifies RQ-VER-025.
    #[test]
    fn names_a_case_module_only_for_letters_digits_and_underscores() {
        let stem = |name: &str| module_stem(OsStr::new(name));
        assert_eq!(
            stem("0123abcdef_1637775.fix").as_deref(),
            Some("0123abcdef_1637775")
        );
        for name in [
            "a.b.fix",
            "a-b.fix",
            "a b.fix",
            "\u{e9}.fix",
            ".fix",
            "a.FIX",
        ] {
            assert_eq!(stem(name), None, "{name}");
        }
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_a_case_with_either_address_space_feature_off() {
        let on = case(vec![account(1, key(2), 0)], &[], 0);
        assert_eq!(in_the_case_format(on.clone()).ok(), Some(on.clone()));
        for feature in ADDRESS_SPACE {
            let mut off = on.clone();
            off.feature_prefixes
                .retain(|prefix| *prefix != feature.prefix());
            let refusal = in_the_case_format(off).unwrap_err();
            assert_eq!(refusal.kind(), "an address-space feature off");
            assert_eq!(
                refusal.to_string(),
                format!(
                    "{} is off; a case states only an input with \
                     virtual_address_space_adjustments and account_data_direct_mapping on, \
                     as every vector at the pin has",
                    feature.name()
                )
            );
        }
    }
}
