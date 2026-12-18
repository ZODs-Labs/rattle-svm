//! `simulate`: runs one request file in `LiteSVM` and prints its trace in the trace format.
//!
//! Usage: `simulate <request.jsonl> [<program-key>=<program.so>]...`, or `simulate --environment` for the
//! record of the environment it runs in; both are described in `verify/README.md`.

use litesvm_runner::{LiteSvmRunner, RunError};
use runner::{Program, ReadError, Runner};
use solana_address::Address;
use std::io::Write;
use std::process::ExitCode;
use std::str::FromStr;
use std::{fmt, fs};

/// So that a wrong path cannot exhaust memory.
const MOST_FILE_BYTES: u64 = 64 * 1024 * 1024;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match simulate(&arguments) {
        Ok(trace) => write_trace(&trace),
        Err(error) => {
            eprintln!("simulate: {error}");
            ExitCode::FAILURE
        }
    }
}

fn simulate(arguments: &[String]) -> Result<String, CommandError> {
    if let [flag] = arguments
        && flag == "--environment"
    {
        return Ok(format!("{}\n", litesvm_runner::environment()));
    }
    let (request_path, program_arguments) = arguments.split_first().ok_or(CommandError::Usage)?;
    let text = String::from_utf8(read_file(request_path)?).map_err(|_| CommandError::NotText {
        path: request_path.clone(),
    })?;
    let request = runner::read_request(&text).map_err(|error| CommandError::Request {
        path: request_path.clone(),
        error,
    })?;
    let programs = program_arguments
        .iter()
        .map(String::as_str)
        .map(program)
        .collect::<Result<Vec<_>, _>>()?;
    let trace = LiteSvmRunner
        .run(&request, &programs)
        .map_err(CommandError::Run)?;
    Ok(runner::render(&trace))
}

fn program(argument: &str) -> Result<Program, CommandError> {
    let malformed = || CommandError::ProgramArgument {
        argument: argument.to_owned(),
    };
    let (key, path) = argument.split_once('=').ok_or_else(malformed)?;
    let key = Address::from_str(key).map_err(|_| malformed())?;
    Ok(Program {
        key,
        elf: read_file(path)?,
    })
}

fn read_file(path: &str) -> Result<Vec<u8>, CommandError> {
    let unreadable = |error: std::io::Error| CommandError::Read {
        path: path.to_owned(),
        reason: error.to_string(),
    };
    let bytes = fs::metadata(path).map_err(unreadable)?.len();
    if bytes > MOST_FILE_BYTES {
        return Err(CommandError::TooLarge {
            path: path.to_owned(),
            bytes,
        });
    }
    fs::read(path).map_err(unreadable)
}

fn write_trace(trace: &str) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    match stdout
        .write_all(trace.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("simulate: cannot write the trace: {error}");
            ExitCode::FAILURE
        }
    }
}

enum CommandError {
    Usage,
    Read { path: String, reason: String },
    TooLarge { path: String, bytes: u64 },
    NotText { path: String },
    Request { path: String, error: ReadError },
    ProgramArgument { argument: String },
    Run(RunError),
}

impl fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => formatter.write_str(
                "usage: simulate <request.jsonl> [<program-key>=<program.so>]..., or simulate --environment",
            ),
            Self::Read { path, reason } => write!(formatter, "cannot read {path}: {reason}"),
            Self::TooLarge { path, bytes } => {
                write!(
                    formatter,
                    "{path} holds {bytes} bytes, more than the {MOST_FILE_BYTES} this command reads"
                )
            }
            Self::NotText { path } => write!(
                formatter,
                "{path} is not UTF-8 text, as a request file must be"
            ),
            Self::Request { path, error } => write!(formatter, "{path}: {error}"),
            Self::ProgramArgument { argument } => {
                write!(
                    formatter,
                    "{argument:?} is not <program-key>=<program.so> with a base58 key"
                )
            }
            Self::Run(error) => write!(formatter, "{error}"),
        }
    }
}
