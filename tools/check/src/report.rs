//! Findings, and the one form in which every check prints them and exits.

use std::cmp::Ordering;
use std::fmt;
use std::process::ExitCode;

use crate::git::CommitId;
use crate::lines::LineNumber;

/// Where a finding points: a line of a tracked file or of a commit's message, or the whole of one.
///
/// Locations sort files before commits, then by path or hash, then the whole before its lines.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Location {
    /// A line of a tracked file, named by its path from the repository's root.
    FileLine {
        /// The file's path.
        path: String,
        /// The line.
        line: LineNumber,
    },
    /// A tracked file, or a folder of them, as a whole.
    File {
        /// The path, ending in `/` for a folder.
        path: String,
    },
    /// A line of a commit's message, where line 1 is the subject.
    CommitLine {
        /// The commit.
        commit: CommitId,
        /// The line.
        line: LineNumber,
    },
    /// A commit as a whole: its parents, its people or its size.
    Commit {
        /// The commit.
        commit: CommitId,
    },
}

impl Location {
    /// A line of a tracked file.
    #[must_use]
    pub fn line(path: &str, line: LineNumber) -> Self {
        Self::FileLine {
            path: path.to_owned(),
            line,
        }
    }

    /// A tracked file or folder as a whole.
    #[must_use]
    pub fn file(path: &str) -> Self {
        Self::File {
            path: path.to_owned(),
        }
    }

    /// A line of a commit's message.
    #[must_use]
    pub fn commit_line(commit: &CommitId, line: LineNumber) -> Self {
        Self::CommitLine {
            commit: commit.clone(),
            line,
        }
    }

    /// A commit as a whole.
    #[must_use]
    pub fn commit(commit: &CommitId) -> Self {
        Self::Commit {
            commit: commit.clone(),
        }
    }

    fn sort_key(&self) -> (bool, &str, Option<LineNumber>) {
        match self {
            Self::FileLine { path, line } => (false, path.as_str(), Some(*line)),
            Self::File { path } => (false, path.as_str(), None),
            Self::CommitLine { commit, line } => (true, commit.as_str(), Some(*line)),
            Self::Commit { commit } => (true, commit.as_str(), None),
        }
    }
}

impl Ord for Location {
    fn cmp(&self, other: &Self) -> Ordering {
        self.sort_key().cmp(&other.sort_key())
    }
}

impl PartialOrd for Location {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Location {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileLine { path, line } => write!(formatter, "{path}:{line}"),
            Self::File { path } => write!(formatter, "{path}"),
            Self::CommitLine { commit, line } => {
                write!(formatter, "commit {}:{line}", commit.short())
            }
            Self::Commit { commit } => write!(formatter, "commit {}", commit.short()),
        }
    }
}

/// Whether a finding fails its check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// The check fails.
    Refusal,
    /// The check prints it and still passes.
    Warning,
}

/// One thing a check found wrong: where, what, and what to do about it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Finding {
    location: Location,
    severity: Severity,
    problem: String,
    remedy: String,
}

impl Finding {
    /// A finding that fails the check. `problem` and `remedy` are sentences without their full stop.
    #[must_use]
    pub fn refusal(
        location: Location,
        problem: impl Into<String>,
        remedy: impl Into<String>,
    ) -> Self {
        Self {
            location,
            severity: Severity::Refusal,
            problem: problem.into(),
            remedy: remedy.into(),
        }
    }

    /// A finding that is printed but does not fail the check.
    #[must_use]
    pub fn warning(
        location: Location,
        problem: impl Into<String>,
        remedy: impl Into<String>,
    ) -> Self {
        Self {
            location,
            severity: Severity::Warning,
            problem: problem.into(),
            remedy: remedy.into(),
        }
    }

    /// Where the finding points.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// Whether the finding fails or only warns.
    #[must_use]
    pub fn severity(&self) -> Severity {
        self.severity
    }

    /// The finding as one line: `<path>:<line>: <check>: <what is wrong>. <what to do>.`
    #[must_use]
    pub fn render(&self, check: &str) -> String {
        let label = match self.severity {
            Severity::Refusal => "",
            Severity::Warning => "warning: ",
        };
        format!(
            "{}: {check}: {label}{}. {}.",
            self.location, self.problem, self.remedy
        )
    }
}

/// Why a check could not judge the repository: its input or its environment is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CannotRun {
    problem: String,
    remedy: String,
}

impl CannotRun {
    /// `problem` and `remedy` are sentences without their full stop.
    #[must_use]
    pub fn new(problem: impl Into<String>, remedy: impl Into<String>) -> Self {
        Self {
            problem: problem.into(),
            remedy: remedy.into(),
        }
    }

    /// What went wrong, without the remedy.
    #[must_use]
    pub fn problem(&self) -> &str {
        &self.problem
    }
}

/// What a check concluded about the repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Conclusion {
    /// The check read everything it needs and judged it.
    Judged(Vec<Finding>),
    /// The check could not judge.
    CannotRun(CannotRun),
    /// The check was not asked to run, for the reason given.
    Skipped(String),
}

impl From<Result<Vec<Finding>, CannotRun>> for Conclusion {
    fn from(result: Result<Vec<Finding>, CannotRun>) -> Self {
        match result {
            Ok(findings) => Self::Judged(findings),
            Err(cannot_run) => Self::CannotRun(cannot_run),
        }
    }
}

/// The status a check exits with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Exit 0: no finding fails the check.
    Passed,
    /// Exit 1: at least one finding fails the check.
    Failed,
    /// Exit 2: bad input or environment.
    CannotRun,
    /// Exit 3: the check did not run.
    Skipped,
}

impl Verdict {
    /// The process exit status that stands for this verdict.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Passed => 0,
            Self::Failed => 1,
            Self::CannotRun => 2,
            Self::Skipped => 3,
        }
    }

    /// The verdict an exit status stands for, if it stands for one.
    #[must_use]
    pub const fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Passed),
            1 => Some(Self::Failed),
            2 => Some(Self::CannotRun),
            3 => Some(Self::Skipped),
            _ => None,
        }
    }
}

/// What a check prints, and the verdict it exits with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// Findings, one per line, sorted by path then line; or the reason the check was skipped.
    pub stdout: String,
    /// Why the check could not run.
    pub stderr: String,
    /// The verdict.
    pub verdict: Verdict,
}

/// Turns a conclusion into what the check named `check` prints. The same conclusion gives the same text.
#[must_use]
pub fn conclude(check: &str, conclusion: Conclusion) -> Report {
    match conclusion {
        Conclusion::Judged(mut findings) => {
            findings.sort();
            findings.dedup();
            let fails = findings.iter().any(|f| f.severity == Severity::Refusal);
            Report {
                stdout: findings.iter().map(|f| f.render(check) + "\n").collect(),
                stderr: String::new(),
                verdict: if fails {
                    Verdict::Failed
                } else {
                    Verdict::Passed
                },
            }
        }
        Conclusion::CannotRun(cannot_run) => Report {
            stdout: String::new(),
            stderr: format!(
                "{check}: cannot run: {}. {}.\n",
                cannot_run.problem, cannot_run.remedy
            ),
            verdict: Verdict::CannotRun,
        },
        Conclusion::Skipped(reason) => Report {
            stdout: format!("{check}: SKIPPED: {reason}.\n"),
            stderr: String::new(),
            verdict: Verdict::Skipped,
        },
    }
}

/// Prints a report to standard output and standard error, and returns its exit status.
pub fn emit(report: &Report) -> ExitCode {
    print!("{}", report.stdout);
    eprint!("{}", report.stderr);
    ExitCode::from(report.verdict.code())
}

#[cfg(test)]
mod tests;
