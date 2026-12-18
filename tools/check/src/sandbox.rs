//! Throwaway git repositories for the checks' tests, with fixed people and dates.
//!
//! Commits are written with git's plumbing, so a message is stored exactly as given.

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};

use crate::git::{CommitId, Identity};

/// The time every throwaway commit carries, in seconds since the Unix epoch.
const FIXED_TIME: &str = "946684800 +0000";

/// A repository in a new folder under the system's temporary folder, removed when dropped.
#[derive(Debug)]
pub struct ThrowawayRepository {
    root: PathBuf,
}

impl ThrowawayRepository {
    /// Creates an empty repository. `name` must differ between tests that run at once.
    ///
    /// # Errors
    /// When the folder cannot be made or git fails.
    pub fn create(name: &str) -> io::Result<Self> {
        let root = env::temp_dir().join(format!("rattle-svm-tools-{}-{name}", process::id()));
        if root.exists() {
            fs::remove_dir_all(&root)?;
        }
        fs::create_dir_all(&root)?;
        let repository = Self { root };
        repository.git(&["init", "--quiet", "--initial-branch=main"], None)?;
        Ok(repository)
    }

    /// The repository's top folder.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Writes a file, making its folders.
    ///
    /// # Errors
    /// When the file cannot be written.
    pub fn write(&self, path: &str, contents: impl AsRef<[u8]>) -> io::Result<()> {
        let full = self.root.join(path);
        if let Some(folder) = full.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(full, contents)
    }

    /// Deletes a file.
    ///
    /// # Errors
    /// When the file cannot be deleted.
    pub fn delete(&self, path: &str) -> io::Result<()> {
        fs::remove_file(self.root.join(path))
    }

    /// Commits every change in the working tree on top of HEAD, by the default person.
    ///
    /// # Errors
    /// When git fails.
    pub fn commit(&self, message: &str) -> io::Result<CommitId> {
        self.commit_by(message, &default_person())
    }

    /// Commits every change in the working tree on top of HEAD, by `person` as author and committer.
    ///
    /// # Errors
    /// When git fails.
    pub fn commit_by(&self, message: &str, person: &Identity) -> io::Result<CommitId> {
        let parents = self.head()?.into_iter().collect::<Vec<_>>();
        let commit = self.write_commit(message, &parents, person)?;
        self.git(&["update-ref", "HEAD", commit.as_str()], None)?;
        Ok(commit)
    }

    /// Commits every change in the working tree with the given parents, leaving HEAD where it is.
    ///
    /// # Errors
    /// When git fails.
    pub fn commit_aside(&self, message: &str, parents: &[CommitId]) -> io::Result<CommitId> {
        self.write_commit(message, parents, &default_person())
    }

    /// Records a merge of HEAD and `other`, with the working tree as its result, and moves HEAD to it.
    ///
    /// # Errors
    /// When git fails or there is no HEAD.
    pub fn merge(&self, message: &str, other: &CommitId) -> io::Result<CommitId> {
        let head = self
            .head()?
            .ok_or_else(|| io::Error::other("a merge needs a HEAD"))?;
        let commit = self.write_commit(message, &[head, other.clone()], &default_person())?;
        self.git(&["update-ref", "HEAD", commit.as_str()], None)?;
        Ok(commit)
    }

    /// Makes git show `replacement` wherever `original` is read, by a replace ref.
    ///
    /// # Errors
    /// When git fails.
    pub fn replace(&self, original: &CommitId, replacement: &CommitId) -> io::Result<()> {
        self.git(&["replace", original.as_str(), replacement.as_str()], None)
            .map(drop)
    }

    /// Makes git read `parents` as the parents of `commit`, by the repository's graft file.
    ///
    /// # Errors
    /// When the file cannot be written.
    pub fn graft(&self, commit: &CommitId, parents: &[CommitId]) -> io::Result<()> {
        let mut line = commit.as_str().to_owned();
        for parent in parents {
            line.push(' ');
            line.push_str(parent.as_str());
        }
        line.push('\n');
        self.write(".git/info/grafts", line)
    }

    fn head(&self) -> io::Result<Option<CommitId>> {
        let output = self
            .command(&["rev-parse", "--verify", "--quiet", "HEAD"])
            .output()?;
        Ok(CommitId::parse(
            String::from_utf8_lossy(&output.stdout).trim(),
        ))
    }

    fn write_commit(
        &self,
        message: &str,
        parents: &[CommitId],
        person: &Identity,
    ) -> io::Result<CommitId> {
        self.git(&["add", "--all"], None)?;
        let tree = self.git(&["write-tree"], None)?;
        let mut arguments = vec!["commit-tree".to_owned(), tree];
        for parent in parents {
            arguments.extend(["-p".to_owned(), parent.as_str().to_owned()]);
        }
        let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        let mut command = self.command(&arguments);
        command
            .env("GIT_AUTHOR_NAME", &person.name)
            .env("GIT_AUTHOR_EMAIL", &person.email)
            .env("GIT_COMMITTER_NAME", &person.name)
            .env("GIT_COMMITTER_EMAIL", &person.email);
        let hash = run_with_input(&mut command, Some(message))?;
        CommitId::parse(&hash)
            .ok_or_else(|| io::Error::other(format!("git printed no hash: {hash}")))
    }

    fn git(&self, arguments: &[&str], input: Option<&str>) -> io::Result<String> {
        run_with_input(&mut self.command(arguments), input)
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(&self.root)
            .args(arguments)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_DATE", FIXED_TIME)
            .env("GIT_COMMITTER_DATE", FIXED_TIME);
        command
    }
}

impl Drop for ThrowawayRepository {
    fn drop(&mut self) {
        // A folder left behind is clutter in the temporary folder and harms no later test.
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn default_person() -> Identity {
    Identity {
        name: "Test Author".to_owned(),
        email: "author@example.invalid".to_owned(),
    }
}

fn run_with_input(command: &mut Command, input: Option<&str>) -> io::Result<String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let (Some(text), Some(mut stdin)) = (input, child.stdin.take()) {
        stdin.write_all(text.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!("git failed: {}", stderr.trim())));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
