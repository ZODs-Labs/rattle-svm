//! A benchmark case of a program's spec: a request, and how its run must end
//! (`verify/bench/specs/README.md`).

use crate::class::ErrorClass;
use crate::program::PROGRAM_KEY;
use runner::{ReadError, Request};
use std::fmt;

/// One benchmark case, read and checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchmarkCase {
    /// The case's name, its files' name without their endings.
    pub name: String,
    /// The run, with the instruction in the spec's written form.
    pub request: Request,
    /// How the run must end.
    pub expected: Expected,
}

/// How a benchmark case's run must end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expected {
    /// A success that prints these trace lines of the kinds `log`, `invoke`, `result` and
    /// `finish`, in order, each without its line feed.
    Success(Vec<String>),
    /// A refusal of this class.
    Refusal(ErrorClass),
}

/// Why a benchmark case's files are not one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BenchmarkCaseError {
    /// The request file is not a request.
    Request(ReadError),
    /// The request runs another program than the one at the suite's key.
    OtherProgram,
    /// The expected file is empty, or a line of it does not end with a line feed.
    UnfinishedExpected,
    /// A line of the expected file is neither a refusal nor a trace line a success prints.
    UnknownLine {
        /// The line, counted from 1.
        line: usize,
    },
    /// The refusal names no class the specs define.
    UnknownClass {
        /// The name given.
        name: String,
    },
    /// A refusal has other lines with it.
    RefusalNotAlone,
    /// A success has no `result` line of success, or more than one.
    NoSuccessResult,
}

const SUCCESS_RESULT: &str = r#"{"kind":"result","status":"success"}"#;
const REFUSAL_START: &str = r#"{"kind":"refusal","class":""#;
const SUCCESS_KINDS: [&str; 4] = [
    r#"{"kind":"log","#,
    r#"{"kind":"invoke","#,
    r#"{"kind":"result","#,
    r#"{"kind":"finish","#,
];

/// Reads the benchmark case `name` from the texts of its request file and its expected file.
///
/// # Errors
/// [`BenchmarkCaseError`] saying which file is wrong and how.
pub fn read_benchmark_case(
    name: &str,
    request: &str,
    expected: &str,
) -> Result<BenchmarkCase, BenchmarkCaseError> {
    let request = runner::read_request(request).map_err(BenchmarkCaseError::Request)?;
    if request.instruction().program_id != PROGRAM_KEY {
        return Err(BenchmarkCaseError::OtherProgram);
    }
    Ok(BenchmarkCase {
        name: name.to_owned(),
        request,
        expected: read_expected(expected)?,
    })
}

fn read_expected(text: &str) -> Result<Expected, BenchmarkCaseError> {
    let body = text
        .strip_suffix('\n')
        .ok_or(BenchmarkCaseError::UnfinishedExpected)?;
    let lines: Vec<&str> = body.split('\n').collect();
    if let Some(class) = lines[0].strip_prefix(REFUSAL_START) {
        if lines.len() > 1 {
            return Err(BenchmarkCaseError::RefusalNotAlone);
        }
        return read_class(class).map(Expected::Refusal);
    }
    for (index, line) in lines.iter().enumerate() {
        if !SUCCESS_KINDS.iter().any(|kind| line.starts_with(kind)) {
            return Err(BenchmarkCaseError::UnknownLine { line: index + 1 });
        }
    }
    let results = lines
        .iter()
        .filter(|line| line.starts_with(SUCCESS_KINDS[2]));
    if results.clone().count() != 1 || !results.clone().all(|line| *line == SUCCESS_RESULT) {
        return Err(BenchmarkCaseError::NoSuccessResult);
    }
    Ok(Expected::Success(
        lines.into_iter().map(str::to_owned).collect(),
    ))
}

fn read_class(rest: &str) -> Result<ErrorClass, BenchmarkCaseError> {
    let name = rest
        .strip_suffix(r#""}"#)
        .ok_or(BenchmarkCaseError::UnknownLine { line: 1 })?;
    ErrorClass::from_name(name).ok_or_else(|| BenchmarkCaseError::UnknownClass {
        name: name.to_owned(),
    })
}

impl fmt::Display for BenchmarkCaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request(error) => write!(formatter, "the request file: {error}"),
            Self::OtherProgram => write!(
                formatter,
                "the request file runs another program than {PROGRAM_KEY}, where every program of the suite runs"
            ),
            Self::UnfinishedExpected => formatter.write_str(
                "the expected file is empty or does not end with a line feed: end every line with one",
            ),
            Self::UnknownLine { line } => write!(
                formatter,
                "line {line} of the expected file is neither a refusal nor a log, invoke, result or finish line"
            ),
            Self::UnknownClass { name } => write!(
                formatter,
                "the expected file names the class {name:?}, which verify/bench/specs/README.md does not define"
            ),
            Self::RefusalNotAlone => {
                formatter.write_str("the expected file has lines after its refusal: a refusal is one line")
            }
            Self::NoSuccessResult => formatter.write_str(
                "the expected file of a success needs exactly one line {\"kind\":\"result\",\"status\":\"success\"}",
            ),
        }
    }
}

impl std::error::Error for BenchmarkCaseError {}

#[cfg(test)]
mod tests {
    use super::*;

    const NO_ACCOUNTS: &str = "{\"kind\":\"input\",\"program\":\"k7FaK87WHGVXzkaoHb7CdVPgkKDQhZ29VLDeBVbDfYn\",\
        \"data\":\"\",\"compute_unit_limit\":\"200000\",\"accounts\":[]}\n";
    const LOG: &str = "{\"kind\":\"log\",\"depth\":\"1\",\"program\":\"k7FaK87WHGVXzkaoHb7CdVPgkKDQhZ29VLDeBVbDfYn\",\
        \"text\":\"Program log: Hello world!\"}";

    fn expected(text: &str) -> Result<Expected, BenchmarkCaseError> {
        read_benchmark_case("a-case", NO_ACCOUNTS, text).map(|case| case.expected)
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn reads_a_success_with_its_lines_in_order() {
        let text = format!("{LOG}\n{SUCCESS_RESULT}\n");
        assert_eq!(
            expected(&text),
            Ok(Expected::Success(vec![
                LOG.to_owned(),
                SUCCESS_RESULT.to_owned()
            ]))
        );
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn reads_a_refusal_and_its_class() {
        let text = "{\"kind\":\"refusal\",\"class\":\"read-only\"}\n";
        assert_eq!(expected(text), Ok(Expected::Refusal(ErrorClass::ReadOnly)));
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn refuses_a_class_the_specs_do_not_define() {
        let text = "{\"kind\":\"refusal\",\"class\":\"too-big\"}\n";
        assert_eq!(
            expected(text),
            Err(BenchmarkCaseError::UnknownClass {
                name: "too-big".to_owned()
            })
        );
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn refuses_a_refusal_with_more_lines() {
        let text = format!("{{\"kind\":\"refusal\",\"class\":\"overflow\"}}\n{LOG}\n");
        assert_eq!(expected(&text), Err(BenchmarkCaseError::RefusalNotAlone));
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn refuses_a_success_without_exactly_one_success_result() {
        assert_eq!(
            expected(&format!("{LOG}\n")),
            Err(BenchmarkCaseError::NoSuccessResult)
        );
        let twice = format!("{SUCCESS_RESULT}\n{SUCCESS_RESULT}\n");
        assert_eq!(expected(&twice), Err(BenchmarkCaseError::NoSuccessResult));
        let failed = "{\"kind\":\"result\",\"status\":\"failure\"}\n";
        assert_eq!(expected(failed), Err(BenchmarkCaseError::NoSuccessResult));
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn refuses_a_line_of_another_kind_an_empty_file_and_a_missing_line_feed() {
        let compute = format!("{SUCCESS_RESULT}\n{{\"kind\":\"compute\",\"units\":\"1\"}}\n");
        assert_eq!(
            expected(&compute),
            Err(BenchmarkCaseError::UnknownLine { line: 2 })
        );
        assert_eq!(expected(""), Err(BenchmarkCaseError::UnfinishedExpected));
        assert_eq!(
            expected(SUCCESS_RESULT),
            Err(BenchmarkCaseError::UnfinishedExpected)
        );
        assert_eq!(
            expected("\n"),
            Err(BenchmarkCaseError::UnknownLine { line: 1 })
        );
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn refuses_a_request_for_another_program() {
        let other = NO_ACCOUNTS.replace(
            "k7FaK87WHGVXzkaoHb7CdVPgkKDQhZ29VLDeBVbDfYn",
            "11111111111111111111111111111111",
        );
        let refused = read_benchmark_case("a-case", &other, &format!("{SUCCESS_RESULT}\n"));
        assert_eq!(refused, Err(BenchmarkCaseError::OtherProgram));
    }
}
