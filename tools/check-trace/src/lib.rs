//! Checks the assurance records.
//!
//! Each record's rows must keep the format of their table, with unique IDs and no cycle of
//! parents, and every record must be tracked. Every citation must name something that exists: a
//! requirement's parent and hazards, a nonconformance's requirements, and a test's or proof's
//! `Verifies` line. A `Verifies` line must stand directly above a Rust test or an `AnTT` definition
//! in a `tests/` or `proofs/` folder; in any other file it is refused.
//!
//! Checked by hand, because a machine cannot see it without false alarms: that a requirement is
//! testable, and that a test verifies what its `Verifies` line says.

mod citations;
mod judge;
mod records;
mod tables;

use check::{CannotRun, Finding};

pub use judge::Snapshot;

/// The name this check reports under.
pub const CHECK: &str = "check-trace";

/// Every finding on the records and their citations.
///
/// # Errors
/// When a record file is not tracked.
pub fn judge_snapshot(snapshot: &Snapshot) -> Result<Vec<Finding>, CannotRun> {
    Ok(judge::assess(snapshot)?.findings)
}
