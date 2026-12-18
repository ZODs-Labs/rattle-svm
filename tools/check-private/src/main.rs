//! Runs check-private over the repository that holds the current folder, with the list that
//! `RATTLE_SVM_PRIVATE_WORDS` names.

use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use check::git::Repository;
use check::{CannotRun, Conclusion, Finding, conclude, emit};
use check_private::{CHECK, LIST_VARIABLE, WordList, judge_commit, judge_file};

fn main() -> ExitCode {
    let conclusion = match env::var_os(LIST_VARIABLE) {
        None => Conclusion::Skipped(format!(
            "{LIST_VARIABLE} is not set; set it to the private-word list to run this check"
        )),
        Some(list) => judge_repository(Path::new(&list)).into(),
    };
    emit(&conclude(CHECK, conclusion))
}

fn judge_repository(list_path: &Path) -> Result<Vec<Finding>, CannotRun> {
    let repository = Repository::discover()?;
    let list = read_list(list_path, &repository)?;
    let mut findings = Vec::new();
    for file in repository.tracked_files()? {
        let contents = repository.read(&file)?;
        findings.extend(judge_file(&file.path, &contents, &list));
    }
    for commit in repository.commits()? {
        findings.extend(judge_commit(&commit, &list));
    }
    Ok(findings)
}

/// Reads the list, refusing one that lies inside the repository, where it could be committed.
fn read_list(list_path: &Path, repository: &Repository) -> Result<WordList, CannotRun> {
    let remedy = "Point it at the list, a UTF-8 file outside every checkout";
    let cannot = |problem: String| {
        CannotRun::new(
            format!("the private-word list that {LIST_VARIABLE} names {problem}"),
            remedy,
        )
    };
    let bytes = fs::read(list_path).map_err(|error| cannot(format!("cannot be read: {error}")))?;
    let text = String::from_utf8(bytes).map_err(|_| cannot("is not UTF-8".to_owned()))?;
    let list =
        fs::canonicalize(list_path).map_err(|error| cannot(format!("cannot be found: {error}")))?;
    let root = fs::canonicalize(repository.root()).map_err(|error| {
        CannotRun::new(
            format!("the repository's folder cannot be found: {error}"),
            "Run the check from inside a clone",
        )
    })?;
    if list.starts_with(&root) {
        return Err(cannot("lies inside the repository".to_owned()));
    }
    WordList::parse(&text)
        .map_err(|_| cannot("holds no word, only comments and blank lines".to_owned()))
}
