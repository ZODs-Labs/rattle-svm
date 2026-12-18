//! Checks the assurance records.
//!
//! Each record's rows must keep the format of their table, and every record must be tracked.
//!
//! Checked by hand, because a machine cannot see it without false alarms: that a requirement is
//! testable.

mod judge;
mod records;
mod tables;

use check::{CannotRun, Finding};

pub use judge::Snapshot;

/// The name this check reports under.
pub const CHECK: &str = "check-trace";

/// Every finding on the records.
///
/// # Errors
/// When a record file is not tracked.
pub fn judge_snapshot(snapshot: &Snapshot) -> Result<Vec<Finding>, CannotRun> {
    Ok(judge::assess(snapshot)?.findings)
}
