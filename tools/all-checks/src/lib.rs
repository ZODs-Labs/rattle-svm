//! Chooses which checks to run, and sums up how each ended: check-all passes only when every
//! check it was asked for ran and passed, so a skipped check never passes as a clean one.

use check::{CannotRun, Verdict};

/// The name this check reports under.
pub const CHECK: &str = "check-all";

/// Every check, in the order check-all runs them.
pub const CHECKS: [&str; 7] = [
    "check-layers",
    "check-trace",
    "check-commits",
    "check-comments",
    "check-private",
    "check-proofs",
    "check-trusted",
];

/// How a check's program ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// It exited with this status.
    Exited(i32),
    /// A signal stopped it.
    Killed,
    /// It could not be started.
    NotStarted,
}

/// One check and how it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    /// The check's name, one of [`CHECKS`].
    pub check: &'static str,
    /// How it ended.
    pub ending: Ending,
}

/// What check-all prints after the checks, and the verdict it exits with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// One line per check: its name, whether it ran, and its result.
    pub table: String,
    /// Passed only when every check ran and passed.
    pub verdict: Verdict,
}

/// The checks to run: every one when `names` is empty, else those named, once each, in the order of
/// [`CHECKS`] whatever the order of `names`.
///
/// # Errors
/// When a name is not a check's.
pub fn select(names: &[String]) -> Result<Vec<&'static str>, CannotRun> {
    if let Some(unknown) = names.iter().find(|name| !CHECKS.contains(&name.as_str())) {
        return Err(CannotRun::new(
            format!("there is no check named {unknown}"),
            format!("Name one or more of {}", CHECKS.join(", ")),
        ));
    }
    Ok(CHECKS
        .into_iter()
        .filter(|check| names.is_empty() || names.iter().any(|name| name == check))
        .collect())
}

/// The table of runs, and the verdict: failed if any check failed, else cannot run if any check could
/// not run or ended in any other way, else skipped if any was skipped, else passed.
#[must_use]
pub fn summarize(runs: &[Run]) -> Summary {
    let verdicts: Vec<Verdict> = runs.iter().map(|run| verdict_of(run.ending)).collect();
    let worst = [Verdict::Failed, Verdict::CannotRun, Verdict::Skipped]
        .into_iter()
        .find(|verdict| verdicts.contains(verdict))
        .unwrap_or(Verdict::Passed);
    let width = runs
        .iter()
        .map(|run| run.check.len())
        .chain(["check".len()])
        .max()
        .unwrap_or_default();
    let header = format!("{:width$}  {:7}  result\n", "check", "ran");
    let lines = runs.iter().map(|run| {
        let (ran, result) = describe(run.ending);
        format!("{:width$}  {ran:7}  {result}\n", run.check)
    });
    let table = std::iter::once(header).chain(lines).collect();
    Summary {
        table,
        verdict: worst,
    }
}

fn verdict_of(ending: Ending) -> Verdict {
    match ending {
        Ending::Exited(code) => Verdict::from_code(code).unwrap_or(Verdict::CannotRun),
        Ending::Killed | Ending::NotStarted => Verdict::CannotRun,
    }
}

/// Whether the check ran, and its result, as the table shows them.
fn describe(ending: Ending) -> (&'static str, String) {
    match ending {
        Ending::Exited(code) => match Verdict::from_code(code) {
            Some(Verdict::Passed) => ("ran", "passed".to_owned()),
            Some(Verdict::Failed) => ("ran", "failed".to_owned()),
            Some(Verdict::CannotRun) => ("ran", "cannot run".to_owned()),
            Some(Verdict::Skipped) => ("skipped", "SKIPPED".to_owned()),
            None => ("ran", format!("ended with exit status {code}")),
        },
        Ending::Killed => ("ran", "stopped by a signal".to_owned()),
        Ending::NotStarted => ("no", "could not start".to_owned()),
    }
}

#[cfg(test)]
mod tests;
