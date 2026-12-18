//! What every check of the repository shares: its tracked files, its history, and one way to report.

pub mod git;
pub mod ids;
pub mod lines;
pub mod paths;
pub mod report;
#[cfg(any(test, feature = "sandbox"))]
pub mod sandbox;

pub use lines::{LineCount, LineNumber};
pub use report::{
    CannotRun, Conclusion, Finding, Location, Report, Severity, Verdict, conclude, emit,
};
