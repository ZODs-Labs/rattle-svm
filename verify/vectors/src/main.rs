//! `read-vectors`: reads every entry of a folder of serialization vectors, and prints why each one
//! it refused was refused, then the counts.
//!
//! Usage: `read-vectors <folder>`, such as
//! `"$RATTLE_SVM_VECTORS/test-vectors/stable/vm_serialization/fixtures"`; `verify/README.md` says more.

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use vectors::{Refusal, Tally, read_case};

/// More than 300 times the largest vector at the pin, 166,732 bytes, and small enough to read whole.
const MOST_VECTOR_BYTES: u64 = 64 * 1024 * 1024;

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    match read_folder(&arguments) {
        Ok(report) => write_report(&report),
        Err(error) => {
            eprintln!("read-vectors: {error}");
            ExitCode::FAILURE
        }
    }
}

fn read_folder(arguments: &[OsString]) -> Result<String, CommandError> {
    let [folder] = arguments else {
        return Err(CommandError::Usage);
    };
    let folder = PathBuf::from(folder);
    let listing =
        fs::read_dir(&folder).map_err(|error| CommandError::Folder(folder.clone(), error))?;
    let mut names = Vec::new();
    for entry in listing {
        let entry = entry.map_err(|error| CommandError::Folder(folder.clone(), error))?;
        names.push(entry.file_name());
    }
    names.sort();
    let mut tally = Tally::default();
    for name in names {
        match read_entry(&folder.join(&name)) {
            Ok(case) => tally.add_read(&case),
            Err(refusal) => {
                let name = name.to_string_lossy();
                tally.add_refused(&name, refusal.kind(), &refusal.to_string());
            }
        }
    }
    Ok(tally.render())
}

fn read_entry(path: &Path) -> Result<vectors::Case, EntryRefusal> {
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

fn write_report(report: &str) -> ExitCode {
    let mut stdout = io::stdout().lock();
    match stdout
        .write_all(report.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("read-vectors: cannot write the counts: {error}");
            ExitCode::FAILURE
        }
    }
}

enum EntryRefusal {
    NotAFile,
    NotAVectorName,
    TooLarge(u64),
    Unreadable(io::Error),
    Case(Refusal),
}

impl EntryRefusal {
    fn kind(&self) -> &'static str {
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

enum CommandError {
    Usage,
    Folder(PathBuf, io::Error),
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => write!(f, "usage: read-vectors <folder of serialization vectors>"),
            Self::Folder(folder, error) => {
                write!(f, "cannot list {}: {error}", folder.display())
            }
        }
    }
}
