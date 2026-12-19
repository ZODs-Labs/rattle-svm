//! What every check of the repository shares: its tracked files, its history, the tables of its
//! documents, the parts of the pinned Rattle, and one way to report.

pub mod git;
pub mod ids;
pub mod json;
pub mod layers;
pub mod lines;
pub mod message;
pub mod paths;
pub mod rattle;
pub mod report;
#[cfg(any(test, feature = "sandbox"))]
pub mod sandbox;
pub mod tables;
pub mod tracked;

/// The last commit made before the standard: the checks judge only the commits after it.
pub const BASE_COMMIT: &str = "83d1e2ebd4e5aa502315321b5b25af0905c0c7cc";

pub use lines::{LineCount, LineNumber};
pub use report::{
    CannotRun, Conclusion, Finding, Location, Report, Severity, Verdict, conclude, emit,
};
