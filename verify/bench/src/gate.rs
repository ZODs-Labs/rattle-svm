//! The gate: an entry is measured only if every benchmark case of its program's spec ends as the
//! case says (ADR-0018's details, section 3).

use crate::benchmark_case::Expected;
use crate::class::{ErrorClass, InstructionError};
use crate::entrant::Entry;
use runner::{Outcome, Trace};
use std::fmt;

/// How a run left its case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Miss {
    /// A success printed other lines than the case expects. `line` counts the expected lines from
    /// 1, and each side is `None` where its lines ran out.
    OtherEffects {
        /// The first line that differs.
        line: usize,
        /// What the case expects there.
        expected: Option<String>,
        /// What the run printed there.
        printed: Option<String>,
    },
    /// The run succeeded, where the case expects a refusal of this class.
    Succeeded(ErrorClass),
    /// The run was refused, where the case expects a success. `result` is the trace's result line.
    Refused {
        /// The run's result line.
        result: String,
    },
    /// The run was refused with an error that does not stand for the class the case expects.
    OtherClass {
        /// The class the case expects.
        expected: ErrorClass,
        /// The run's result line.
        result: String,
        /// The classes the error does stand for in this entry.
        means: Vec<ErrorClass>,
    },
}

/// The trace lines a success compares, by how each starts.
const COMPARED_KINDS: [&str; 4] = [
    r#"{"kind":"log","#,
    r#"{"kind":"invoke","#,
    r#"{"kind":"result","#,
    r#"{"kind":"finish","#,
];
const RESULT_KIND: &str = r#"{"kind":"result","#;

/// Whether `trace`, a run of `entry`, ends as `expected` says.
///
/// # Errors
/// [`Miss`] saying how the run differs from its case.
pub fn judge(expected: &Expected, trace: &Trace, entry: &Entry) -> Result<(), Miss> {
    let printed = runner::render(trace);
    match (expected, &trace.outcome) {
        (Expected::Success(lines), Outcome::Success { .. }) => compare_lines(lines, &printed),
        (Expected::Success(_), Outcome::Failure { .. }) => Err(Miss::Refused {
            result: result_line(&printed),
        }),
        (Expected::Refusal(class), Outcome::Success { .. }) => Err(Miss::Succeeded(*class)),
        (Expected::Refusal(class), Outcome::Failure { error }) => {
            let means =
                InstructionError::of(error).map_or_else(Vec::new, |error| entry.classes(error));
            if means.contains(class) {
                Ok(())
            } else {
                Err(Miss::OtherClass {
                    expected: *class,
                    result: result_line(&printed),
                    means,
                })
            }
        }
    }
}

fn compare_lines(expected: &[String], printed: &str) -> Result<(), Miss> {
    let compared: Vec<&str> = printed
        .lines()
        .filter(|line| COMPARED_KINDS.iter().any(|kind| line.starts_with(kind)))
        .collect();
    let lines = expected.len().max(compared.len());
    for index in 0..lines {
        let wanted = expected.get(index).map(String::as_str);
        let got = compared.get(index).copied();
        if wanted != got {
            return Err(Miss::OtherEffects {
                line: index + 1,
                expected: wanted.map(str::to_owned),
                printed: got.map(str::to_owned),
            });
        }
    }
    Ok(())
}

fn result_line(printed: &str) -> String {
    printed
        .lines()
        .find(|line| line.starts_with(RESULT_KIND))
        .unwrap_or_default()
        .to_owned()
}

impl fmt::Display for Miss {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let none = || "nothing".to_owned();
        match self {
            Self::OtherEffects {
                line,
                expected,
                printed,
            } => write!(
                formatter,
                "line {line} of the expected effects is {}, but the run printed {}",
                expected.clone().unwrap_or_else(none),
                printed.clone().unwrap_or_else(none)
            ),
            Self::Succeeded(class) => write!(
                formatter,
                "the run succeeded, but the spec refuses this case as {}",
                class.name()
            ),
            Self::Refused { result } => {
                write!(
                    formatter,
                    "the run was refused, {result}, but the spec has it succeed"
                )
            }
            Self::OtherClass {
                expected,
                result,
                means,
            } => {
                let names: Vec<&str> = means.iter().map(|class| class.name()).collect();
                write!(
                    formatter,
                    "the run was refused, {result}, which stands for [{}] in this entry, not {}",
                    names.join(", "),
                    expected.name()
                )
            }
        }
    }
}

impl std::error::Error for Miss {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrant::Encoding;
    use crate::program::{PROGRAM_KEY, Program};
    use runner::{ComputeUnits, ErrorValue, Fields, Input, KeyedAccount};
    use solana_address::Address;

    const COUNTER: Entry = Entry {
        program: Program::Counter,
        encoding: Encoding::Prefixed(&[1]),
        own_errors: &[(
            InstructionError::Named("InvalidAccountData"),
            ErrorClass::ReadOnly,
        )],
    };

    fn run(outcome: Outcome) -> Trace {
        Trace {
            input: Input {
                program: PROGRAM_KEY,
                loader: Address::new_from_array([2; 32]),
                elf_sha256: [0; 32],
                data: vec![1],
                compute_unit_limit: ComputeUnits(200_000),
                accounts: Vec::new(),
            },
            accounts: Vec::new(),
            events: Vec::new(),
            outcome,
            compute_units: ComputeUnits(32),
        }
    }

    fn success() -> Trace {
        run(Outcome::Success {
            finish: Vec::<KeyedAccount>::new(),
        })
    }

    fn refused_with(name: &'static str) -> Trace {
        run(Outcome::Failure {
            error: ErrorValue::Variant {
                name: "InstructionError",
                fields: Fields::Tuple(vec![
                    ErrorValue::Integer(0),
                    ErrorValue::Variant {
                        name,
                        fields: Fields::Unit,
                    },
                ]),
            },
        })
    }

    fn success_lines() -> Expected {
        Expected::Success(vec![r#"{"kind":"result","status":"success"}"#.to_owned()])
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn passes_a_success_that_prints_the_expected_lines() {
        assert_eq!(judge(&success_lines(), &success(), &COUNTER), Ok(()));
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn passes_a_refusal_whose_error_the_entry_gives_that_class() {
        let read_only = Expected::Refusal(ErrorClass::ReadOnly);
        assert_eq!(
            judge(&read_only, &refused_with("InvalidAccountData"), &COUNTER),
            Ok(())
        );
        let overflow = Expected::Refusal(ErrorClass::Overflow);
        assert_eq!(
            judge(&overflow, &refused_with("ArithmeticOverflow"), &COUNTER),
            Ok(())
        );
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn fails_an_entry_that_skips_a_check() {
        let missed = judge(
            &Expected::Refusal(ErrorClass::Overflow),
            &success(),
            &COUNTER,
        );
        assert_eq!(missed, Err(Miss::Succeeded(ErrorClass::Overflow)));
        assert_eq!(
            missed.unwrap_err().to_string(),
            "the run succeeded, but the spec refuses this case as overflow"
        );
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn fails_a_refusal_of_another_class() {
        let missed = judge(
            &Expected::Refusal(ErrorClass::TooSmall),
            &refused_with("InvalidAccountData"),
            &COUNTER,
        );
        assert_eq!(
            missed.unwrap_err().to_string(),
            "the run was refused, {\"kind\":\"result\",\"status\":\"failure\",\"error\":\
             {\"InstructionError\":[\"0\",\"InvalidAccountData\"]}}, which stands for \
             [read-only] in this entry, not too-small"
        );
    }

    /// A refusal with an error that means no class in this entry fails every refusal case.
    fn assert_no_class_passes(trace: &Trace) {
        for class in [
            ErrorClass::MissingAccount,
            ErrorClass::ReadOnly,
            ErrorClass::WrongOwner,
            ErrorClass::TooSmall,
            ErrorClass::Overflow,
        ] {
            let missed = judge(&Expected::Refusal(class), trace, &COUNTER);
            assert!(
                matches!(missed, Err(Miss::OtherClass { ref means, .. }) if means.is_empty()),
                "{class:?}: {missed:?}"
            );
        }
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn fails_a_panic_that_the_entry_gives_no_class() {
        assert_no_class_passes(&refused_with("ProgramFailedToComplete"));
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn fails_an_access_violation_that_empties_the_meter() {
        let mut fault = refused_with("ProgramFailedToComplete");
        fault.compute_units = fault.input.compute_unit_limit;
        assert_no_class_passes(&fault);
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn fails_a_run_out_of_compute_units() {
        assert_no_class_passes(&refused_with("ComputationalBudgetExceeded"));
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn fails_a_refusal_of_the_transaction_itself() {
        let refused = run(Outcome::Failure {
            error: ErrorValue::Variant {
                name: "ProgramAccountNotFound",
                fields: Fields::Unit,
            },
        });
        assert_no_class_passes(&refused);
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn fails_a_refusal_where_the_case_succeeds() {
        let missed = judge(
            &success_lines(),
            &refused_with("ArithmeticOverflow"),
            &COUNTER,
        );
        assert!(matches!(missed, Err(Miss::Refused { .. })));
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn fails_a_success_with_a_line_more_or_less() {
        let log = r#"{"kind":"log","depth":"1","program":"k7FaK87WHGVXzkaoHb7CdVPgkKDQhZ29VLDeBVbDfYn","text":"Program log: Hello world!"}"#;
        let expected = Expected::Success(vec![
            log.to_owned(),
            r#"{"kind":"result","status":"success"}"#.to_owned(),
        ]);
        let missed = judge(&expected, &success(), &COUNTER);
        assert_eq!(
            missed,
            Err(Miss::OtherEffects {
                line: 1,
                expected: Some(log.to_owned()),
                printed: Some(r#"{"kind":"result","status":"success"}"#.to_owned()),
            })
        );
        let short = Expected::Success(Vec::new());
        assert!(matches!(
            judge(&short, &success(), &COUNTER),
            Err(Miss::OtherEffects {
                line: 1,
                expected: None,
                ..
            })
        ));
    }
}
