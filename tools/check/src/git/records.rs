//! The records git prints: the files of a tree, commits and the files a commit changes.

use std::collections::BTreeSet;

use crate::lines::LineCount;
use crate::report::CannotRun;

/// Fields of one commit in the output of `git log` with [`LOG_FORMAT`].
const LOG_FIELDS: usize = 7;

/// The `git log` format that [`parse_log`] reads.
pub(super) const LOG_FORMAT: &str = "--format=%H%x00%P%x00%an%x00%ae%x00%cn%x00%ce%x00%B";

/// A commit's full hash, as git prints it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommitId(String);

impl CommitId {
    /// Digits of a short hash in a finding or a trace.
    pub const SHORT_DIGITS: usize = 12;

    /// Reads a full SHA-1 or SHA-256 hash in lowercase hexadecimal.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let is_hex = text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        (is_hex && (text.len() == 40 || text.len() == 64)).then(|| Self(text.to_owned()))
    }

    /// The full hash.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The first twelve digits.
    #[must_use]
    pub fn short(&self) -> &str {
        &self.0[..Self::SHORT_DIGITS]
    }
}

/// What HEAD's tree says a tracked path is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// A file.
    Regular,
    /// A file with its executable bit set.
    Executable,
    /// A symbolic link. Its content is the link's target.
    Symlink,
    /// A commit of another repository. It has no content here.
    Submodule,
}

/// A file of HEAD's tree, by its path from the repository's root, with `/` between folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackedFile {
    /// The path.
    pub path: String,
    /// What it is.
    pub kind: FileKind,
    /// The object that holds its content.
    pub(super) object: String,
}

/// A name and an email, as a commit records its author or committer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    /// The name.
    pub name: String,
    /// The email.
    pub email: String,
}

/// A commit as `git log` prints it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    /// Its hash.
    pub id: CommitId,
    /// Its parents' hashes, none for a root commit.
    pub parents: Vec<CommitId>,
    /// Who wrote it.
    pub author: Identity,
    /// Who committed it.
    pub committer: Identity,
    /// The whole message, subject first.
    pub message: String,
}

/// One file a commit changes, with the lines it adds and deletes. A binary file counts no lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The file's path.
    pub path: String,
    /// Lines added.
    pub added_lines: LineCount,
    /// Lines deleted.
    pub deleted_lines: LineCount,
}

/// Reads the output of `git ls-tree -r -z`.
///
/// # Errors
/// When a record is malformed or has an unknown mode.
pub(super) fn parse_tree(output: &[u8]) -> Result<Vec<TrackedFile>, CannotRun> {
    let text = String::from_utf8_lossy(output);
    split_records(&text).map(parse_tree_record).collect()
}

/// Reads the output of `git log -z` with `LOG_FORMAT`.
///
/// # Errors
/// When the output does not split into whole commits.
pub(super) fn parse_log(output: &[u8]) -> Result<Vec<Commit>, CannotRun> {
    let text = String::from_utf8_lossy(output);
    let fields: Vec<&str> = split_records(&text).collect();
    let (commits, rest) = fields.as_chunks::<LOG_FIELDS>();
    if !rest.is_empty() {
        return Err(unexpected("log"));
    }
    commits.iter().map(parse_commit).collect()
}

/// Reads the output of `git diff-tree -z --numstat` without rename detection.
///
/// # Errors
/// When a record is malformed.
pub(super) fn parse_numstat(output: &[u8]) -> Result<Vec<Change>, CannotRun> {
    let text = String::from_utf8_lossy(output);
    split_records(&text)
        .map(|record| {
            let mut parts = record.splitn(3, '\t');
            let (Some(added), Some(deleted), Some(path)) =
                (parts.next(), parts.next(), parts.next())
            else {
                return Err(unexpected("diff-tree"));
            };
            Ok(Change {
                path: path.to_owned(),
                added_lines: count_lines(added)?,
                deleted_lines: count_lines(deleted)?,
            })
        })
        .collect()
}

/// Reads the output of `git ls-tree -z --name-only`.
pub(super) fn parse_paths(output: &[u8]) -> BTreeSet<String> {
    split_records(&String::from_utf8_lossy(output))
        .map(str::to_owned)
        .collect()
}

/// The records of NUL-terminated output.
fn split_records(text: &str) -> impl Iterator<Item = &str> {
    text.split_terminator('\0')
}

fn parse_tree_record(record: &str) -> Result<TrackedFile, CannotRun> {
    let (header, path) = record
        .split_once('\t')
        .ok_or_else(|| unexpected("ls-tree"))?;
    let mut fields = header.split(' ');
    let (Some(mode), Some(_type), Some(object)) = (fields.next(), fields.next(), fields.next())
    else {
        return Err(unexpected("ls-tree"));
    };
    let kind = match mode {
        "100644" => FileKind::Regular,
        "100755" => FileKind::Executable,
        "120000" => FileKind::Symlink,
        "160000" => FileKind::Submodule,
        _ => return Err(unexpected("ls-tree")),
    };
    Ok(TrackedFile {
        path: path.to_owned(),
        kind,
        object: object.to_owned(),
    })
}

fn parse_commit(fields: &[&str; LOG_FIELDS]) -> Result<Commit, CannotRun> {
    let [
        id,
        parents,
        author_name,
        author_email,
        committer_name,
        committer_email,
        message,
    ] = fields;
    let commit_id = |text: &str| CommitId::parse(text).ok_or_else(|| unexpected("log"));
    Ok(Commit {
        id: commit_id(id)?,
        parents: parents
            .split_whitespace()
            .map(commit_id)
            .collect::<Result<_, _>>()?,
        author: Identity {
            name: (*author_name).to_owned(),
            email: (*author_email).to_owned(),
        },
        committer: Identity {
            name: (*committer_name).to_owned(),
            email: (*committer_email).to_owned(),
        },
        message: (*message).to_owned(),
    })
}

fn count_lines(field: &str) -> Result<LineCount, CannotRun> {
    if field == "-" {
        return Ok(LineCount::default());
    }
    field
        .parse()
        .map(LineCount::new)
        .map_err(|_| unexpected("diff-tree"))
}

fn unexpected(command: &str) -> CannotRun {
    CannotRun::new(
        format!("git {command} printed output this check cannot read"),
        "Check that git is version 2.38 or later",
    )
}

#[cfg(test)]
mod tests;
