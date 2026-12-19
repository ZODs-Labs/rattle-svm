//! `read-vectors`: reads every entry of a folder of serialization vectors, and prints why each one
//! it refused was refused, then the counts.
//!
//! Usage: `read-vectors <folder>`, such as
//! `"$RATTLE_SVM_VECTORS/test-vectors/stable/vm_serialization/fixtures"`; `verify/README.md` says more.

use std::ffi::OsString;
use std::fmt;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use vectors::{FolderError, Tally, read_folder};

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    match report(&arguments) {
        Ok(report) => write_report(&report),
        Err(error) => {
            eprintln!("read-vectors: {error}");
            ExitCode::FAILURE
        }
    }
}

fn report(arguments: &[OsString]) -> Result<String, CommandError> {
    let [folder] = arguments else {
        return Err(CommandError::Usage);
    };
    let mut tally = Tally::default();
    for entry in read_folder(Path::new(folder)).map_err(CommandError::Folder)? {
        match entry.read {
            Ok(vector) => tally.add_read(vector.case()),
            Err(refusal) => tally.add_refused(&entry.name, refusal.kind(), &refusal.to_string()),
        }
    }
    Ok(tally.render())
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

enum CommandError {
    Usage,
    Folder(FolderError),
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => write!(f, "usage: read-vectors <folder of serialization vectors>"),
            Self::Folder(error) => write!(f, "{error}"),
        }
    }
}
