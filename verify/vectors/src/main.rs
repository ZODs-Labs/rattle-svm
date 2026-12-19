//! `read-vectors`: reads every entry of a folder of serialization vectors, and prints why each one
//! it refused was refused, then the counts. With `--declarations` it prints instead, for each
//! vector that it read, the name of its case module, how many declarations seam S7 fixes for it and
//! the names of its claims.
//!
//! Usage: `read-vectors [--declarations] <folder>`, such as
//! `"$RATTLE_SVM_VECTORS/test-vectors/stable/vm_serialization/fixtures"`; `verify/README.md` says more.

use std::ffi::OsString;
use std::fmt;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use vectors::{FolderError, Tally, case_declarations, module_name, read_folder};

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
    match arguments {
        [folder] => counts(Path::new(folder)),
        [option, folder] if option == "--declarations" => declarations(Path::new(folder)),
        _ => Err(CommandError::Usage),
    }
}

fn declarations(folder: &Path) -> Result<String, CommandError> {
    let lines: Vec<String> = read_folder(folder)
        .map_err(CommandError::Folder)?
        .into_iter()
        .filter_map(|entry| entry.read.ok())
        .map(|vector| {
            let declarations = case_declarations(vector.case());
            format!(
                "{} {} {}\n",
                module_name(&vector),
                declarations.count,
                declarations.claims.join(" ")
            )
        })
        .collect();
    Ok(lines.concat())
}

fn counts(folder: &Path) -> Result<String, CommandError> {
    let mut tally = Tally::default();
    for entry in read_folder(folder).map_err(CommandError::Folder)? {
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
            Self::Usage => write!(
                f,
                "usage: read-vectors [--declarations] <folder of serialization vectors>"
            ),
            Self::Folder(error) => write!(f, "{error}"),
        }
    }
}
