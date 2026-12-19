//! `bench`: runs every entrant's built programs on the benchmark cases of their specs, and writes
//! the run's record and its table.
//!
//! Usage: `bench <built folder> <new folder>`, as `docs/bench.md` describes.

use bench::{
    AGAVE_RELEASE, BenchmarkCase, ENTRANTS, Entrant, Entry, EntryRecord, EntryResult, FileError,
    Manifest, ManifestError, PINS, Pin, ReadCasesError, Record, Runtime, measure, read_cases,
    read_file, read_manifest, read_pins, read_text, record_json, record_table,
};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match bench(&arguments) {
        Ok(table) => {
            print!("{table}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("bench: {error}");
            ExitCode::FAILURE
        }
    }
}

fn bench(arguments: &[String]) -> Result<String, CommandError> {
    let [built, out] = arguments else {
        return Err(CommandError::Usage);
    };
    let out = Path::new(out);
    if out.exists() {
        return Err(CommandError::RecordExists(out.to_path_buf()));
    }
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("specs");
    check_specs_committed(&specs)?;
    let record = Record {
        suite: suite_commit()?,
        runtime: runtime(),
        entries: run_entries(Path::new(built), &specs)?,
    };
    let table = record_table(&record);
    fs::create_dir_all(out).map_err(|error| CommandError::write(out, &error))?;
    for (name, text) in [
        ("record.json", record_json(&record)),
        ("table.md", table.clone()),
    ] {
        let path = out.join(name);
        fs::write(&path, text).map_err(|error| CommandError::write(&path, &error))?;
    }
    Ok(table)
}

fn runtime() -> Runtime {
    let environment = litesvm_runner::environment();
    Runtime {
        agave: AGAVE_RELEASE,
        litesvm: environment.litesvm,
        feature_list_sha256: environment.feature_list_sha256,
    }
}

fn run_entries(built: &Path, specs: &Path) -> Result<Vec<EntryRecord>, CommandError> {
    let pins = read_pins(PINS).map_err(|line| CommandError::Pins { line })?;
    let mut entries = Vec::new();
    for entrant in ENTRANTS {
        let pin =
            pins.iter()
                .find(|pin| pin.name == entrant.source)
                .ok_or(CommandError::NoPin {
                    source: entrant.source,
                })?;
        let folder = built.join(entrant.name);
        let manifest = read_built(&folder, &entrant, pin)?;
        for entry in entrant.entries {
            let cases = read_cases(specs, entry.program).map_err(CommandError::Cases)?;
            let result = match &manifest {
                Some(manifest) => measure_built(manifest, &folder, entry, &cases)?,
                None => EntryResult::NotBuilt(format!("{} holds no build", folder.display())),
            };
            let toolchain = manifest.as_ref().map_or_else(
                || "not built".to_owned(),
                |manifest| manifest.toolchain.clone(),
            );
            entries.push(EntryRecord {
                entrant,
                program: entry.program,
                pin: pin.clone(),
                toolchain,
                result,
            });
        }
    }
    Ok(entries)
}

/// The manifest of an entrant's build, checked against the pins; `None` when nothing was built.
fn read_built(
    folder: &Path,
    entrant: &Entrant,
    pin: &Pin,
) -> Result<Option<Manifest>, CommandError> {
    if !folder.exists() {
        return Ok(None);
    }
    let path = folder.join("manifest");
    let manifest_error = |error| CommandError::Manifest {
        path: path.clone(),
        error,
    };
    let text = read_text(&path).map_err(CommandError::File)?;
    let manifest = read_manifest(&text).map_err(manifest_error)?;
    manifest
        .check_source(entrant, pin)
        .map_err(manifest_error)?;
    Ok(Some(manifest))
}

fn measure_built(
    manifest: &Manifest,
    folder: &Path,
    entry: &Entry,
    cases: &[BenchmarkCase],
) -> Result<EntryResult, CommandError> {
    let file = format!("{}.so", entry.program.name());
    let path = folder.join(&file);
    if !path.exists() {
        return Ok(EntryResult::NotBuilt(format!("the build wrote no {file}")));
    }
    let elf = read_file(&path).map_err(CommandError::File)?;
    manifest
        .check_program(&file, &elf)
        .map_err(|error| CommandError::Manifest {
            path: folder.join("manifest"),
            error,
        })?;
    Ok(measure(entry, cases, &elf).map_or_else(EntryResult::Failing, EntryResult::Measured))
}

/// The specs are the suite only as committed, so a run refuses an untracked or changed file in them.
fn check_specs_committed(specs: &Path) -> Result<(), CommandError> {
    let specs = specs.to_string_lossy();
    let changed = git(&[
        "status",
        "--porcelain",
        "--untracked-files=all",
        "--",
        &specs,
    ])?;
    if changed.is_empty() {
        Ok(())
    } else {
        Err(CommandError::SpecsNotCommitted(changed))
    }
}

/// The commit of this checkout, and whether files differ from it.
fn suite_commit() -> Result<String, CommandError> {
    let commit = git(&["rev-parse", "HEAD"])?;
    let changes = git(&["status", "--porcelain", "--untracked-files=no"])?;
    if changes.is_empty() {
        Ok(commit)
    } else {
        Ok(format!("{commit} with changes not committed"))
    }
}

fn git(arguments: &[&str]) -> Result<String, CommandError> {
    Command::new("git")
        .args(["-C", env!("CARGO_MANIFEST_DIR")])
        .args(arguments)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .ok_or(CommandError::NoCommit)
}

enum CommandError {
    Usage,
    RecordExists(PathBuf),
    Write { path: PathBuf, reason: String },
    File(FileError),
    Cases(ReadCasesError),
    Manifest { path: PathBuf, error: ManifestError },
    Pins { line: usize },
    NoPin { source: &'static str },
    NoCommit,
    SpecsNotCommitted(String),
}

impl CommandError {
    fn write(path: &Path, error: &std::io::Error) -> Self {
        Self::Write {
            path: path.to_path_buf(),
            reason: error.to_string(),
        }
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => formatter.write_str(
                "usage: bench <built folder> <new folder>: the folder verify/bench/build wrote, and one for the record",
            ),
            Self::RecordExists(path) => write!(
                formatter,
                "{} exists: name a new folder for the record",
                path.display()
            ),
            Self::Write { path, reason } => {
                write!(formatter, "cannot write {}: {reason}", path.display())
            }
            Self::File(error) => write!(formatter, "{error}"),
            Self::Cases(error) => write!(formatter, "{error}"),
            Self::Manifest { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::Pins { line } => write!(
                formatter,
                "line {line} of verify/bench/pins does not have four fields"
            ),
            Self::NoPin { source } => {
                write!(formatter, "verify/bench/pins has no line named {source}")
            }
            Self::NoCommit => {
                formatter.write_str("git cannot name this checkout's commit or its changes")
            }
            Self::SpecsNotCommitted(changed) => write!(
                formatter,
                "the specs hold files that differ from the commit, so no commit names this suite: commit or remove them\n{changed}"
            ),
        }
    }
}
