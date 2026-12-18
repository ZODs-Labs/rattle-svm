//! Runs the checks named on the command line, or every check, each as its own program from the
//! folder this program was built into, then prints which ran and how each ended.

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use check::{CannotRun, Conclusion, conclude, emit};
use check_all::{CHECK, Ending, Run, Summary, select, summarize};

fn main() -> ExitCode {
    let names: Vec<String> = env::args().skip(1).collect();
    match run_checks(&names) {
        Ok(summary) => {
            print!("{}", summary.table);
            ExitCode::from(summary.verdict.code())
        }
        Err(cannot_run) => emit(&conclude(CHECK, Conclusion::CannotRun(cannot_run))),
    }
}

fn run_checks(names: &[String]) -> Result<Summary, CannotRun> {
    let checks = select(names)?;
    let folder = build_folder()?;
    let runs: Vec<Run> = checks
        .into_iter()
        .map(|check| Run {
            check,
            ending: run(&folder, check),
        })
        .collect();
    Ok(summarize(&runs))
}

/// The folder that holds this program and, built beside it, every check.
fn build_folder() -> Result<PathBuf, CannotRun> {
    let program = env::current_exe().map_err(|error| {
        CannotRun::new(
            format!("cannot find where check-all runs from: {error}"),
            "Run it through tools/check-all",
        )
    })?;
    program.parent().map(Path::to_path_buf).ok_or_else(|| {
        CannotRun::new(
            "check-all runs from no folder",
            "Run it through tools/check-all",
        )
    })
}

fn run(folder: &Path, check: &str) -> Ending {
    match Command::new(folder.join(check)).status() {
        Ok(status) => status.code().map_or(Ending::Killed, Ending::Exited),
        Err(error) => {
            eprintln!("{CHECK}: cannot start {check}: {error}. Build it with tools/check-all.");
            Ending::NotStarted
        }
    }
}
