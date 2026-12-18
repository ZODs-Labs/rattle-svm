//! Judges the assurance records of the repository that holds the current folder, or, given
//! `write`, writes the trace they give. The only part of check-trace that runs git or writes files.

use std::env;
use std::fs;
use std::process::ExitCode;

use check::git::{CommitId, Repository};
use check::{BASE_COMMIT, CannotRun, Conclusion, conclude, emit};
use check_trace::{CHECK, Generated, Snapshot, TRACE_PATH, TracedCommit, generate, judge_snapshot};

/// The argument that makes check-trace write the trace rather than judge it.
const WRITE: &str = "write";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let conclusion = match arguments.as_slice() {
        [] => read_repository()
            .and_then(|(_, snapshot)| judge_snapshot(&snapshot))
            .into(),
        [mode] if mode == WRITE => write_trace(),
        _ => Conclusion::CannotRun(CannotRun::new(
            format!("check-trace takes no argument, or `{WRITE}`"),
            "Run it through tools/check-all or tools/trace",
        )),
    };
    emit(&conclude(CHECK, conclusion))
}

fn write_trace() -> Conclusion {
    let (repository, snapshot) = match read_repository() {
        Ok(read) => read,
        Err(cannot_run) => return Conclusion::CannotRun(cannot_run),
    };
    match generate(&snapshot) {
        Err(cannot_run) => Conclusion::CannotRun(cannot_run),
        Ok(Generated::Refused(findings)) => Conclusion::Judged(findings),
        Ok(Generated::Trace(text)) => match fs::write(repository.root().join(TRACE_PATH), text) {
            Ok(()) => Conclusion::Judged(Vec::new()),
            Err(error) => Conclusion::CannotRun(CannotRun::new(
                format!("cannot write {TRACE_PATH}: {error}"),
                "Check that docs/assurance/ exists and is writable",
            )),
        },
    }
}

/// Every tracked file, and the commits after the base with the files each changes.
fn read_repository() -> Result<(Repository, Snapshot), CannotRun> {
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
    Ok((repository, snapshot))
}
