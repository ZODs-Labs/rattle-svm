//! Runs check-comments over every tracked file of the repository that holds the current folder.

use std::process::ExitCode;

use check::git::Repository;
use check::{CannotRun, Finding, conclude, emit};
use check_comments::{CHECK, judge_file};

fn main() -> ExitCode {
    emit(&conclude(CHECK, judge_repository().into()))
}

fn judge_repository() -> Result<Vec<Finding>, CannotRun> {
    let repository = Repository::discover()?;
    let mut findings = Vec::new();
    for file in repository.tracked_files()? {
        let contents = repository.read(&file)?;
        findings.extend(judge_file(&file.path, &contents));
    }
    Ok(findings)
}
