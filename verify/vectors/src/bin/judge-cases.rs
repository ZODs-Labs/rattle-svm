//! `judge-cases`: decides a conformance run's verdict from the texts that `toolchain/check-vectors` keeps
//! (`toolchain/README.md`, Conformance), and prints it.
//!
//! Usage: `judge-cases report <declarations> <report> <known refusals>` judges `AnTT`'s report and prints the
//! recheck's plan, a line `module-in-part <module>` for each module that the recheck leaves out. `judge-cases recheck
//! <declarations> <report> <known refusals> <cache files> <kernel output>` judges the slow kernel's recheck of the
//! cache for that plan, given the names in the cache's top folder and what its one call printed, and prints what the
//! run checked.

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use vectors::{Failure, Malformed, Plan, Recheck, Texts, judge_recheck, judge_report, summary};

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let verdict = match judged(&arguments) {
        Ok(verdict) => verdict,
        Err(error) => {
            eprintln!("judge-cases: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut stdout = io::stdout().lock();
    match stdout
        .write_all(verdict.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("judge-cases: cannot write the verdict: {error}");
            ExitCode::FAILURE
        }
    }
}

fn judged(arguments: &[OsString]) -> Result<String, CommandError> {
    let Some((mode, files)) = arguments.split_first() else {
        return Err(CommandError::Usage);
    };
    let texts: Vec<String> = files.iter().map(read).collect::<Result<_, _>>()?;
    match (mode.to_str(), texts.as_slice()) {
        (Some("report"), [declarations, report, known]) => {
            let plan = judge_report(Texts {
                declarations,
                report,
                known,
            })
            .map_err(CommandError::Failed)?;
            Ok(plan_lines(&plan))
        }
        (Some("recheck"), [declarations, report, known, cache_files, output]) => {
            let texts = Texts {
                declarations,
                report,
                known,
            };
            let plan = judge_report(texts).map_err(CommandError::Failed)?;
            let recheck = Recheck {
                cache_files,
                output,
            };
            let items = judge_recheck(texts, &plan, recheck).map_err(CommandError::Failed)?;
            summary(texts, &plan, items).map_err(CommandError::Malformed)
        }
        _ => Err(CommandError::Usage),
    }
}

fn read(path: &OsString) -> Result<String, CommandError> {
    fs::read_to_string(path).map_err(|error| CommandError::Read(PathBuf::from(path), error))
}

fn plan_lines(plan: &Plan) -> String {
    let mut lines = String::new();
    for module in &plan.modules_in_part {
        lines.push_str("module-in-part ");
        lines.push_str(module);
        lines.push('\n');
    }
    lines
}

enum CommandError {
    Usage,
    Read(PathBuf, io::Error),
    Failed(Vec<Failure>),
    Malformed(Malformed),
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => write!(
                f,
                "usage: judge-cases report <declarations> <report> <known refusals>, or judge-cases recheck \
                 <declarations> <report> <known refusals> <cache files> <kernel output>"
            ),
            Self::Read(path, error) => write!(f, "cannot read {}: {error}", path.display()),
            Self::Failed(failures) => {
                let lines: Vec<String> = failures.iter().map(ToString::to_string).collect();
                write!(f, "the run fails:\n{}", lines.join("\n"))
            }
            Self::Malformed(error) => write!(f, "{error}"),
        }
    }
}
