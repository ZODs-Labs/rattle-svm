//! Runs check-commits over the history of the repository that holds the current folder. The only
//! part of check-commits that runs git.

use std::process::ExitCode;

use check::git::{CommitId, Repository};
use check::{BASE_COMMIT, CannotRun, Finding, conclude, emit};
use check_commits::{CHECK, Recorded, judge_commit, missing_base};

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
    if !repository.contains(&base)? {
        return Ok(vec![missing_base(&base)]);
    }
    let mut findings = Vec::new();
    for commit in repository.commits_after(&base)? {
        let changes = repository.changes(&commit.id)?;
        let tree = repository.tree_paths(&commit.id)?;
        findings.extend(judge_commit(&Recorded {
            commit: &commit,
            changes: &changes,
            tree: &tree,
        }));
    }
    Ok(findings)
}
