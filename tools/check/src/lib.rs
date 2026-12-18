//! What every check of the repository shares: its history, and one way to report.

pub mod git;
pub mod lines;
pub mod report;

pub use lines::{LineCount, LineNumber};
pub use report::{
    CannotRun, Conclusion, Finding, Location, Report, Severity, Verdict, conclude, emit,
};
