//! Judges the assurance records of the repository that holds the current folder. The only part of
//! check-trace that runs git or reads files.

use std::process::ExitCode;

use check::git::Repository;
use check::{CannotRun, Finding, conclude, emit};
use check_trace::{CHECK, Snapshot, judge_snapshot};

fn main() -> ExitCode {
    emit(&conclude(CHECK, judge_repository().into()))
}

fn judge_repository() -> Result<Vec<Finding>, CannotRun> {
    let repository = Repository::discover()?;
    let mut snapshot = Snapshot::default();
    for file in repository.tracked_files()? {
        let contents = repository.read(&file)?;
        snapshot.add_file(file.path, &contents);
    }
    judge_snapshot(&snapshot)
}
