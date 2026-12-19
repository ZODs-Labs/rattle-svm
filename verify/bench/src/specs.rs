//! Reads a program's benchmark cases from `verify/bench/specs/<program>/`: each
//! `<case>.request.jsonl` with its `<case>.expected.jsonl`, in name order.

use crate::benchmark_case::{BenchmarkCase, BenchmarkCaseError, read_benchmark_case};
use crate::files::{FileError, read_text};
use crate::program::Program;
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

const REQUEST: &str = ".request.jsonl";
const EXPECTED: &str = ".expected.jsonl";

/// Why a program's benchmark cases could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadCasesError {
    /// A file or the folder could not be read.
    File(FileError),
    /// A file in the folder is neither a request file nor the expected file of one.
    StrayFile(PathBuf),
    /// A request file has no expected file beside it.
    MissingExpected(PathBuf),
    /// A benchmark case's files are not a benchmark case.
    Case {
        /// The benchmark case, its files' path without their endings.
        path: PathBuf,
        /// What is wrong with it.
        error: BenchmarkCaseError,
    },
}

/// Every benchmark case of `program` in the folder `specs`, in name order.
///
/// # Errors
/// [`ReadCasesError`] for a folder or file that cannot be read, a file that belongs to no benchmark
/// case, a request without its expected file, or a benchmark case that does not read.
pub fn read_cases(specs: &Path, program: Program) -> Result<Vec<BenchmarkCase>, ReadCasesError> {
    let folder = specs.join(program.name());
    let refused = |error: std::io::Error| {
        ReadCasesError::File(FileError::Read {
            path: folder.clone(),
            reason: error.to_string(),
        })
    };
    let mut requests = BTreeSet::new();
    let mut expected = BTreeSet::new();
    for item in fs::read_dir(&folder).map_err(refused)? {
        let file = item
            .map_err(refused)?
            .file_name()
            .to_string_lossy()
            .into_owned();
        match (file.strip_suffix(REQUEST), file.strip_suffix(EXPECTED)) {
            (Some(name), None) => requests.insert(name.to_owned()),
            (None, Some(name)) => expected.insert(name.to_owned()),
            _ => return Err(ReadCasesError::StrayFile(folder.join(file))),
        };
    }
    if let Some(name) = expected.difference(&requests).next() {
        return Err(ReadCasesError::StrayFile(
            folder.join(format!("{name}{EXPECTED}")),
        ));
    }
    requests
        .iter()
        .map(|name| read_case(&folder, name, expected.contains(name)))
        .collect()
}

fn read_case(
    folder: &Path,
    name: &str,
    has_expected: bool,
) -> Result<BenchmarkCase, ReadCasesError> {
    let expected_path = folder.join(format!("{name}{EXPECTED}"));
    if !has_expected {
        return Err(ReadCasesError::MissingExpected(expected_path));
    }
    let request =
        read_text(&folder.join(format!("{name}{REQUEST}"))).map_err(ReadCasesError::File)?;
    let expected = read_text(&expected_path).map_err(ReadCasesError::File)?;
    read_benchmark_case(name, &request, &expected).map_err(|error| ReadCasesError::Case {
        path: folder.join(name),
        error,
    })
}

impl fmt::Display for ReadCasesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => write!(formatter, "{error}"),
            Self::StrayFile(path) => write!(
                formatter,
                "{} is neither a request file nor the expected file of one: remove it or give it its pair",
                path.display()
            ),
            Self::MissingExpected(path) => write!(
                formatter,
                "{} is missing: every request file needs its expected file",
                path.display()
            ),
            Self::Case { path, error } => {
                write!(formatter, "benchmark case {}: {error}", path.display())
            }
        }
    }
}

impl std::error::Error for ReadCasesError {}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUEST_TEXT: &str = "{\"kind\":\"input\",\"program\":\"k7FaK87WHGVXzkaoHb7CdVPgkKDQhZ29VLDeBVbDfYn\",\
        \"data\":\"\",\"compute_unit_limit\":\"200000\",\"accounts\":[]}\n";
    const EXPECTED_TEXT: &str = "{\"kind\":\"result\",\"status\":\"success\"}\n";

    /// A folder of our own, `<temp>/<test>/noop/`, holding the files given.
    fn specs(test: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("bench-specs-{test}-{}", std::process::id()));
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        fs::create_dir_all(root.join("noop")).unwrap();
        for (name, text) in files {
            fs::write(root.join("noop").join(name), text).unwrap();
        }
        root
    }

    fn names(cases: &[BenchmarkCase]) -> Vec<&str> {
        cases.iter().map(|case| case.name.as_str()).collect()
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn reads_the_benchmark_cases_in_name_order() {
        let root = specs(
            "order",
            &[
                ("b.request.jsonl", REQUEST_TEXT),
                ("b.expected.jsonl", EXPECTED_TEXT),
                ("a.request.jsonl", REQUEST_TEXT),
                ("a.expected.jsonl", EXPECTED_TEXT),
            ],
        );
        let cases = read_cases(&root, Program::Noop).unwrap();
        assert_eq!(names(&cases), ["a", "b"]);
        fs::remove_dir_all(root).unwrap();
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn refuses_a_stray_file() {
        let root = specs(
            "stray",
            &[
                ("a.request.jsonl", REQUEST_TEXT),
                ("a.expected.jsonl", EXPECTED_TEXT),
                ("notes.md", "a note"),
            ],
        );
        let refused = read_cases(&root, Program::Noop);
        assert_eq!(
            refused,
            Err(ReadCasesError::StrayFile(root.join("noop/notes.md")))
        );
        fs::remove_dir_all(root).unwrap();
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn refuses_an_expected_file_without_its_request() {
        let root = specs("orphan", &[("a.expected.jsonl", EXPECTED_TEXT)]);
        let refused = read_cases(&root, Program::Noop);
        assert_eq!(
            refused,
            Err(ReadCasesError::StrayFile(
                root.join("noop/a.expected.jsonl")
            ))
        );
        fs::remove_dir_all(root).unwrap();
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn refuses_a_request_without_its_expected_file() {
        let root = specs("missing", &[("a.request.jsonl", REQUEST_TEXT)]);
        let refused = read_cases(&root, Program::Noop);
        assert_eq!(
            refused,
            Err(ReadCasesError::MissingExpected(
                root.join("noop/a.expected.jsonl")
            ))
        );
        assert!(
            refused
                .unwrap_err()
                .to_string()
                .ends_with("every request file needs its expected file")
        );
        fs::remove_dir_all(root).unwrap();
    }

    /// The counts are the specs' own tables, so a benchmark case dropped or added alone is caught.
    /// Verifies RQ-VER-068.
    #[test]
    fn reads_every_benchmark_case_that_the_specs_list() {
        let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("specs");
        let counts: Vec<(Program, usize)> = Program::ALL
            .iter()
            .map(|program| (*program, read_cases(&specs, *program).unwrap().len()))
            .collect();
        assert_eq!(
            counts,
            [
                (Program::Noop, 2),
                (Program::Log, 1),
                (Program::CompareKeys, 3),
                (Program::Counter, 8),
                (Program::TransferLamports, 10),
            ]
        );
    }
}
