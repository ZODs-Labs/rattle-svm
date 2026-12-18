//! What every check of the repository shares: one way to report.

pub mod lines;
pub mod report;

pub use lines::LineNumber;
pub use report::{Finding, Location, Severity};
