//! Refuses a merge commit after the base, and a history that does not contain the base. A commit
//! over 200 changed lines draws a warning only.
//!
//! Checked by hand, because a machine cannot see it without false alarms: that the subject is in
//! the imperative, that the commit holds one idea, and that the body says why.

mod judge;

pub use judge::{Recorded, judge_commit, missing_base};

/// The name this check reports under.
pub const CHECK: &str = "check-commits";
