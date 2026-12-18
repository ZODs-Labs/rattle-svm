//! Findings, and the one form in which every check prints them.

use std::cmp::Ordering;
use std::fmt;

use crate::lines::LineNumber;

/// Where a finding points: a line of a tracked file, or the whole of one.
///
/// Locations sort by path, then the whole file before its lines.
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

    fn sort_key(&self) -> (&str, Option<LineNumber>) {
        match self {
            Self::FileLine { path, line } => (path.as_str(), Some(*line)),
            Self::File { path } => (path.as_str(), None),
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

#[cfg(test)]
mod tests;
