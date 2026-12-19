//! Runs one entry on every benchmark case of its program's spec, on the runner, and measures it only
//! if it passes them all.

use crate::benchmark_case::BenchmarkCase;
use crate::class::InstructionError;
use crate::elf::{self, ElfError, SbpfVersion};
use crate::entrant::Entry;
use crate::gate;
use crate::program::PROGRAM_KEY;
use litesvm_runner::LiteSvmRunner;
use runner::{ComputeUnits, Outcome, Program as Deployment, Request, RequestError, Runner, Trace};
use solana_instruction::Instruction;

/// What an entry costs, once it has passed every case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measurement {
    /// The SHA-256 of the ELF the runtime ran.
    pub elf_sha256: [u8; 32],
    /// The ELF's size.
    pub so_bytes: u64,
    /// The size of its `.text` section, or why it could not be read.
    pub text_bytes: Result<u64, ElfError>,
    /// The sBPF version the ELF states, or why it could not be read.
    pub sbpf_version: Result<SbpfVersion, ElfError>,
    /// The compute units of each benchmark case, in the cases' order.
    pub costs: Vec<CaseCost>,
}

/// How a run that passed its benchmark case ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// The instruction succeeded.
    Success,
    /// The program refused, by its exit code, a panic or an abort.
    RefusedByProgram,
    /// The runtime refused, by a check of what the program did.
    RefusedByRuntime,
    /// The VM faulted, and the runtime charged every unit left, so the units are no cost of the
    /// program's (`docs/seams/trace.md`, `compute`).
    VmFault,
}

/// The compute units one benchmark case's run used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseCost {
    /// The case's name.
    pub case: String,
    /// The instruction data the entry was given, in its own encoding.
    pub data: Vec<u8>,
    /// How the run ended.
    pub ending: Ending,
    /// The compute units the runtime reports.
    pub compute_units: ComputeUnits,
}

impl Measurement {
    /// How many of the entry's refusals its program made itself, and how many refusals there were.
    #[must_use]
    pub fn refusals_by_program(&self) -> (usize, usize) {
        let refusals = self
            .costs
            .iter()
            .filter(|cost| cost.ending != Ending::Success);
        let by_program = refusals
            .clone()
            .filter(|cost| cost.ending == Ending::RefusedByProgram)
            .count();
        (by_program, refusals.count())
    }
}

/// How `trace` ended: a VM fault when it used every unit of its limit, else whoever gave its error.
#[must_use]
pub fn ending(trace: &Trace) -> Ending {
    let Outcome::Failure { error } = &trace.outcome else {
        return Ending::Success;
    };
    if trace.compute_units == trace.input.compute_unit_limit {
        return Ending::VmFault;
    }
    match InstructionError::of(error) {
        Some(error) if error.is_the_programs() => Ending::RefusedByProgram,
        Some(_) | None => Ending::RefusedByRuntime,
    }
}

/// A case an entry did not pass, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missed {
    /// The case's name.
    pub case: String,
    /// What went wrong, in words.
    pub reason: String,
}

/// Runs `entry`, whose program is `elf`, on each of `cases`.
///
/// # Errors
/// Every case the entry did not pass, with the reason, so it has no measurement.
pub fn measure(
    entry: &Entry,
    cases: &[BenchmarkCase],
    elf: &[u8],
) -> Result<Measurement, Vec<Missed>> {
    let mut costs = Vec::new();
    let mut missed = Vec::new();
    let mut elf_sha256 = None;
    for case in cases {
        match run_case(entry, case, elf) {
            Ok(trace) => {
                elf_sha256 = Some(trace.input.elf_sha256);
                costs.push(CaseCost {
                    case: case.name.clone(),
                    ending: ending(&trace),
                    data: trace.input.data,
                    compute_units: trace.compute_units,
                });
            }
            Err(reason) => missed.push(Missed {
                case: case.name.clone(),
                reason,
            }),
        }
    }
    match (missed.is_empty(), elf_sha256) {
        (true, Some(elf_sha256)) => Ok(Measurement {
            elf_sha256,
            so_bytes: elf.len() as u64,
            text_bytes: elf::text_bytes(elf),
            sbpf_version: elf::sbpf_version(elf),
            costs,
        }),
        (true, None) => Err(vec![Missed {
            case: String::new(),
            reason: "the program has no cases".to_owned(),
        }]),
        (false, _) => Err(missed),
    }
}

/// The run of one case, if it ends as the case says.
///
/// # Errors
/// Why the run gave no trace, or how it left its case.
fn run_case(entry: &Entry, case: &BenchmarkCase, elf: &[u8]) -> Result<Trace, String> {
    let request = encoded(&case.request, entry).map_err(|error| error.to_string())?;
    let program = Deployment {
        key: PROGRAM_KEY,
        elf: elf.to_vec(),
    };
    let trace = LiteSvmRunner
        .run(&request, &[program])
        .map_err(|error| format!("the runner gave no trace: {error}"))?;
    gate::judge(&case.expected, &trace, entry).map_err(|miss| miss.to_string())?;
    Ok(trace)
}

fn encoded(request: &Request, entry: &Entry) -> Result<Request, RequestError> {
    let written = request.instruction();
    let instruction = Instruction {
        program_id: written.program_id,
        accounts: written.accounts.clone(),
        data: entry.encoding.encode(&written.data),
    };
    Request::new(
        instruction,
        request.compute_unit_limit(),
        request.accounts().to_vec(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use runner::{ErrorValue, Fields, Input};
    use solana_address::Address;

    fn run(outcome: Outcome, units: u64) -> Trace {
        Trace {
            input: Input {
                program: PROGRAM_KEY,
                loader: Address::new_from_array([2; 32]),
                elf_sha256: [0; 32],
                data: Vec::new(),
                compute_unit_limit: ComputeUnits(200_000),
                accounts: Vec::new(),
            },
            accounts: Vec::new(),
            events: Vec::new(),
            outcome,
            compute_units: ComputeUnits(units),
        }
    }

    fn refused_with(name: &'static str, units: u64) -> Trace {
        let inner = ErrorValue::Variant {
            name,
            fields: Fields::Unit,
        };
        run(
            Outcome::Failure {
                error: ErrorValue::Variant {
                    name: "InstructionError",
                    fields: Fields::Tuple(vec![ErrorValue::Integer(0), inner]),
                },
            },
            units,
        )
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn tells_who_refused_a_run() {
        let success = run(Outcome::Success { finish: Vec::new() }, 30);
        assert_eq!(ending(&success), Ending::Success);
        assert_eq!(
            ending(&refused_with("NotEnoughAccountKeys", 5)),
            Ending::RefusedByProgram
        );
        assert_eq!(
            ending(&refused_with("ProgramFailedToComplete", 62)),
            Ending::RefusedByProgram
        );
        assert_eq!(
            ending(&refused_with("ReadonlyLamportChange", 27)),
            Ending::RefusedByRuntime
        );
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn calls_a_run_that_used_its_whole_limit_a_vm_fault() {
        assert_eq!(
            ending(&refused_with("ExternalAccountDataModified", 200_000)),
            Ending::VmFault
        );
        assert_eq!(
            ending(&refused_with("ProgramFailedToComplete", 200_000)),
            Ending::VmFault
        );
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn counts_the_refusals_the_program_made_itself() {
        let cost = |ending| CaseCost {
            case: String::new(),
            data: Vec::new(),
            ending,
            compute_units: ComputeUnits(1),
        };
        let measurement = Measurement {
            elf_sha256: [0; 32],
            so_bytes: 0,
            text_bytes: Ok(0),
            sbpf_version: Ok(SbpfVersion(0)),
            costs: vec![
                cost(Ending::Success),
                cost(Ending::RefusedByProgram),
                cost(Ending::RefusedByRuntime),
                cost(Ending::VmFault),
            ],
        };
        assert_eq!(measurement.refusals_by_program(), (1, 3));
    }
}
