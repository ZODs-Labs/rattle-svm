//! Refuses commits after the base that break the form of the standard's Commits section: a merge,
//! a commit that parks unfinished work, a subject out of form or over 72 characters, a scope that
//! names nothing the commit changes, a missing body, and trailers that are foreign, repeated,
//! malformed or out of place. A commit over 200 changed lines draws a warning only.
//!
//! Checked by hand, because a machine cannot see it without false alarms: that the subject is in
//! the imperative, that the commit holds one idea, and that the body says why.

mod judge;
mod subject;

pub use judge::{Recorded, judge_commit, missing_base};

/// The name this check reports under.
pub const CHECK: &str = "check-commits";
