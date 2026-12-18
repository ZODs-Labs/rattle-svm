//! Runs check-proofs over the files HEAD tracks in the repository that holds the current folder.

use std::process::ExitCode;

use check::git::Repository;
use check::{CannotRun, Finding, conclude, emit};
use check_proofs::{CHECK, Tracked, judge, needs_text};

fn main() -> ExitCode {
    emit(&conclude(CHECK, judge_repository().into()))
}

fn judge_repository() -> Result<Vec<Finding>, CannotRun> {
    let repository = Repository::discover()?;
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
    judge(&files)
}
