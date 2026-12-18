//! Judges the assurance records of the repository that holds the current folder. The only part of
//! check-trace that runs git or reads files.

use std::process::ExitCode;

use check::git::{CommitId, Repository};
use check::{BASE_COMMIT, CannotRun, Finding, conclude, emit};
use check_trace::{CHECK, Snapshot, TracedCommit, judge_snapshot};

fn main() -> ExitCode {
    emit(&conclude(CHECK, judge_repository().into()))
}

fn judge_repository() -> Result<Vec<Finding>, CannotRun> {
    let base = CommitId::parse(BASE_COMMIT).ok_or_else(|| {
        CannotRun::new(
            "the base commit is not a full hash",
            "Fix the constant BASE_COMMIT",
        )
    })?;
    let repository = Repository::discover()?;
    let mut snapshot = Snapshot::default();
    for file in repository.tracked_files()? {
        let contents = repository.read(&file)?;
        snapshot.add_file(file.path, &contents);
    }
    if !repository.contains(&base)? {
        return Err(CannotRun::new(
            format!(
                "the history of HEAD does not contain the base commit {}",
                base.short()
            ),
            "Run check-commits to see why, and rebase the branch",
        ));
    }
    for commit in repository.commits_after(&base)? {
        let changes = repository.changes(&commit.id)?;
        snapshot.commits.push(TracedCommit::new(commit, &changes));
    }
    judge_snapshot(&snapshot)
}
