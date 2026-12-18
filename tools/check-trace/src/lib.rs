//! Checks the assurance records and every citation of them, and the trace generated from them.
//!
//! Each record's rows must keep the format of their table, with unique IDs and no cycle of
//! parents. Every citation must name something that exists: a requirement's parent and hazards,
//! a nonconformance's requirements, a test's or proof's `Verifies` line, and a commit's `Req`,
//! `Hazard`, `ADR` and `Deviation` trailers. A `Verifies` line must stand directly above a Rust
//! test or an `AnTT` definition in a `tests/` or `proofs/` folder; in any other file it is refused.
//! The tracked trace must be the one the records give.
//!
//! Checked by hand, because a machine cannot see it without false alarms: that a requirement is
//! testable, and that a test verifies what its `Verifies` line says.

mod citations;
mod crates;
mod judge;
mod records;
mod tables;
mod trace;

use check::{CannotRun, Finding, Location};

pub use judge::{Snapshot, TracedCommit};

/// The name this check reports under.
pub const CHECK: &str = "check-trace";

/// Where the generated trace lives, from the repository's root.
pub const TRACE_PATH: &str = "docs/assurance/TRACE.md";

/// The trace the records give, or the findings that keep it from being written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Generated {
    /// The trace, as Markdown.
    Trace(String),
    /// What is wrong with the records or their citations.
    Refused(Vec<Finding>),
}

/// Every finding on the records and their citations, and on the tracked trace.
///
/// # Errors
/// When a record file is not tracked.
pub fn judge_snapshot(snapshot: &Snapshot) -> Result<Vec<Finding>, CannotRun> {
    let assessment = judge::assess(snapshot)?;
    let expected = trace::render(&assessment);
    let mut findings = assessment.findings;
    let problem = match snapshot.files.get(TRACE_PATH) {
        Some(tracked) if *tracked == expected => None,
        Some(_) => Some("the trace differs from the one the records give"),
        None => Some("the trace is not tracked"),
    };
    findings.extend(problem.map(|problem| {
        Finding::refusal(
            Location::file(TRACE_PATH),
            problem,
            "Run `tools/trace` and commit TRACE.md on its own",
        )
    }));
    Ok(findings)
}

/// The trace the records give, unless they or their citations have findings.
///
/// # Errors
/// When a record file is not tracked.
pub fn generate(snapshot: &Snapshot) -> Result<Generated, CannotRun> {
    let assessment = judge::assess(snapshot)?;
    if assessment.findings.is_empty() {
        Ok(Generated::Trace(trace::render(&assessment)))
    } else {
        Ok(Generated::Refused(assessment.findings))
    }
}
