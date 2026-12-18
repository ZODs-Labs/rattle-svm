//! The repository as git records it: the tracked files and the history.
//!
//! Everything here runs `git`; reading what git prints is pure, in `records`.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::report::CannotRun;

mod records;

pub use records::{Change, Commit, CommitId, FileKind, Identity, TrackedFile};
use records::{LOG_FORMAT, parse_log, parse_numstat, parse_paths, parse_tree};

/// The largest tracked file a check reads: 32 MiB.
pub const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;

/// Settings that keep git's output the same whatever the user's configuration says.
const STABLE_OUTPUT: [&str; 6] = [
    "-c",
    "core.quotePath=false",
    "-c",
    "log.showSignature=false",
    "-c",
    "i18n.logOutputEncoding=UTF-8",
];

/// A git repository, reached by running `git` in its top folder.
#[derive(Clone, Debug)]
pub struct Repository {
    root: PathBuf,
}

impl Repository {
    /// The repository that holds the current folder.
    ///
    /// # Errors
    /// When git is missing or the current folder is in no repository.
    pub fn discover() -> Result<Self, CannotRun> {
        Self::open(Path::new("."))
    }

    /// The repository that holds `folder`.
    ///
    /// # Errors
    /// When git is missing or `folder` is in no repository.
    pub fn open(folder: &Path) -> Result<Self, CannotRun> {
        let output = run(Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(["rev-parse", "--show-toplevel"]))?;
        let root = String::from_utf8_lossy(&output)
            .trim_end_matches('\n')
            .to_owned();
        Ok(Self {
            root: PathBuf::from(root),
        })
    }

    /// The repository's top folder.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Every file of HEAD's tree, in git's order; none in a repository with no commit. The checks
    /// judge what HEAD holds, so a change made only in the working tree neither hides nor adds a fault.
    ///
    /// # Errors
    /// When git fails.
    pub fn tracked_files(&self) -> Result<Vec<TrackedFile>, CannotRun> {
        let head = self.git_status(&["rev-parse", "--verify", "--quiet", "HEAD"])?;
        if !head.status.success() {
            return Ok(Vec::new());
        }
        parse_tree(&self.git(&["ls-tree", "-r", "-z", "--full-tree", "HEAD"])?)
    }

    /// A tracked file's content as HEAD holds it. A symbolic link's content is its target, as git
    /// stores it, so a link is never followed; a submodule has none.
    ///
    /// # Errors
    /// When git fails, or the file is over [`MAX_FILE_BYTES`].
    pub fn read(&self, file: &TrackedFile) -> Result<Vec<u8>, CannotRun> {
        if file.kind == FileKind::Submodule {
            return Ok(Vec::new());
        }
        let size = self.git(&["cat-file", "-s", file.object.as_str()])?;
        let bytes: u64 = String::from_utf8_lossy(&size).trim().parse().map_err(|_| {
            CannotRun::new(
                format!("git printed no size for the tracked file {}", file.path),
                "Check that git is version 2.38 or later",
            )
        })?;
        if bytes > MAX_FILE_BYTES {
            return Err(CannotRun::new(
                format!(
                    "the tracked file {} is over {MAX_FILE_BYTES} bytes",
                    file.path
                ),
                "Keep large files out of the repository",
            ));
        }
        self.git(&["cat-file", "blob", file.object.as_str()])
    }

    /// Whether `ancestor` is HEAD or one of its ancestors. A hash the repository lacks is not.
    ///
    /// # Errors
    /// When git fails for any other reason.
    pub fn contains(&self, ancestor: &CommitId) -> Result<bool, CannotRun> {
        let object = format!("{}^{{commit}}", ancestor.as_str());
        let exists = self.git_status(&["cat-file", "-e", &object])?;
        if !exists.status.success() {
            return Ok(false);
        }
        let output =
            self.git_status(&["merge-base", "--is-ancestor", ancestor.as_str(), "HEAD"])?;
        match output.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(git_failed(&output)),
        }
    }

    /// The commits reachable from HEAD and not from `base`, oldest first.
    ///
    /// # Errors
    /// When git fails.
    pub fn commits_after(&self, base: &CommitId) -> Result<Vec<Commit>, CannotRun> {
        let range = format!("{}..HEAD", base.as_str());
        parse_log(&self.git(&["log", "-z", "--reverse", LOG_FORMAT, &range])?)
    }

    /// Every commit reachable from HEAD, oldest first. None in a repository with no commit.
    ///
    /// # Errors
    /// When git fails.
    pub fn commits(&self) -> Result<Vec<Commit>, CannotRun> {
        let head = self.git_status(&["rev-parse", "--verify", "--quiet", "HEAD"])?;
        if !head.status.success() {
            return Ok(Vec::new());
        }
        parse_log(&self.git(&["log", "-z", "--reverse", LOG_FORMAT, "HEAD"])?)
    }

    /// The files a commit changes against its first parent, or against nothing for a root commit.
    /// A merge commit changes nothing here.
    ///
    /// # Errors
    /// When git fails.
    pub fn changes(&self, commit: &CommitId) -> Result<Vec<Change>, CannotRun> {
        let arguments = [
            "diff-tree",
            "-r",
            "-z",
            "--numstat",
            "--no-renames",
            "--no-commit-id",
            "--root",
        ];
        let output = self.git(&[&arguments[..], &[commit.as_str()]].concat())?;
        parse_numstat(&output)
    }

    /// Every file and folder path in a commit's tree.
    ///
    /// # Errors
    /// When git fails.
    pub fn tree_paths(&self, commit: &CommitId) -> Result<BTreeSet<String>, CannotRun> {
        let output = self.git(&["ls-tree", "-r", "-t", "-z", "--name-only", commit.as_str()])?;
        Ok(parse_paths(&output))
    }

    fn git(&self, arguments: &[&str]) -> Result<Vec<u8>, CannotRun> {
        run(&mut self.command(arguments))
    }

    fn git_status(&self, arguments: &[&str]) -> Result<Output, CannotRun> {
        self.command(arguments)
            .output()
            .map_err(|error| cannot_start_git(&error))
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(&self.root)
            .args(STABLE_OUTPUT)
            .args(arguments);
        command
    }
}

fn run(command: &mut Command) -> Result<Vec<u8>, CannotRun> {
    let output = command.output().map_err(|error| cannot_start_git(&error))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(git_failed(&output))
    }
}

fn cannot_start_git(error: &io::Error) -> CannotRun {
    CannotRun::new(
        format!("cannot start git: {error}"),
        "Install git and put it on PATH",
    )
}

fn git_failed(output: &Output) -> CannotRun {
    let stderr = String::from_utf8_lossy(&output.stderr);
    CannotRun::new(
        format!("git failed: {}", stderr.trim()),
        "Run the check from inside a clone of the repository",
    )
}

#[cfg(test)]
mod tests;
