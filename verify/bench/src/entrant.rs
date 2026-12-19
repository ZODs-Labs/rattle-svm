//! The entrants: whose programs are measured, which line of `verify/bench/pins` fetches their code,
//! how each writes a case's instruction, and which of its errors stand for which class.

use crate::class::{ErrorClass, InstructionError};
use crate::program::Program;

/// An author's programs, built with one toolchain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entrant {
    /// The entrant's name: `verify/bench/build` writes its programs to a folder of this name.
    pub name: &'static str,
    /// The name of the line of `verify/bench/pins` that fetches its code.
    pub source: &'static str,
    /// Its entries, one for each program it has one for.
    pub entries: &'static [Entry],
}

/// One entrant's program for one program of the suite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The program of the suite it enters.
    pub program: Program,
    /// How it writes the spec's instruction.
    pub encoding: Encoding,
    /// Its errors that mean a class only in this program, beyond those that mean one in any.
    pub own_errors: &'static [(InstructionError, ErrorClass)],
}

/// How an entry writes the instruction of a case, given the spec's written form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// As the spec writes it.
    AsWritten,
    /// The spec's form after these bytes, the entry's own tag for the instruction.
    Prefixed(&'static [u8]),
}

impl Encoding {
    /// The bytes the entry is given for an instruction the spec writes as `written`.
    #[must_use]
    pub fn encode(self, written: &[u8]) -> Vec<u8> {
        match self {
            Self::AsWritten => written.to_vec(),
            Self::Prefixed(tag) => [tag, written].concat(),
        }
    }
}

impl Entry {
    /// The classes `error` may stand for in this entry: the one it means in any program, and those
    /// the entry gives it.
    #[must_use]
    pub fn classes(&self, error: InstructionError) -> Vec<ErrorClass> {
        let own = self
            .own_errors
            .iter()
            .filter(|(own, _)| *own == error)
            .map(|(_, class)| *class);
        error.runtime_class().into_iter().chain(own).collect()
    }
}

/// A panic in a Rust program, here the unwrap of the instruction data as 8 bytes.
const PANIC: InstructionError = InstructionError::Named("ProgramFailedToComplete");
/// The runtime's balance check, here after a subtraction that wraps: a release build has no
/// overflow checks unless its profile asks for them (the Cargo Book, Profiles), and rosetta's asks
/// for none.
const UNBALANCED: InstructionError = InstructionError::Named("UnbalancedInstruction");
const INVALID_ACCOUNT_DATA: InstructionError = InstructionError::Named("InvalidAccountData");

/// Rosetta's `transfer-lamports`, in Rust and with Pinocchio, reads its amount with `unwrap` and
/// subtracts it with `-`.
const ROSETTA_TRANSFER_ERRORS: [(InstructionError, ErrorClass); 2] = [
    (PANIC, ErrorClass::InvalidInstruction),
    (UNBALANCED, ErrorClass::InsufficientFunds),
];

/// lean-svm's `Counter` and `rust-counter` take an opcode byte first; 1 is increment
/// (`Examples/Counter.lean` and `benchmarks/rust-counter/src/lib.rs`).
const INCREMENT: Encoding = Encoding::Prefixed(&[1]);

/// Every entrant measured, in the order of the table.
pub const ENTRANTS: [Entrant; 4] = [
    Entrant {
        name: "rosetta-rust",
        source: "rosetta",
        entries: &[
            Entry {
                program: Program::Log,
                encoding: Encoding::AsWritten,
                own_errors: &[],
            },
            Entry {
                program: Program::CompareKeys,
                encoding: Encoding::AsWritten,
                // `pubkey/src/lib.rs` returns 1 when the keys differ.
                own_errors: &[(InstructionError::Custom(1), ErrorClass::WrongOwner)],
            },
            Entry {
                program: Program::TransferLamports,
                encoding: Encoding::AsWritten,
                own_errors: &ROSETTA_TRANSFER_ERRORS,
            },
        ],
    },
    Entrant {
        name: "rosetta-pinocchio",
        source: "rosetta",
        entries: &[Entry {
            program: Program::TransferLamports,
            encoding: Encoding::AsWritten,
            own_errors: &ROSETTA_TRANSFER_ERRORS,
        }],
    },
    Entrant {
        name: "lean-svm-lean",
        source: "lean-svm",
        entries: &[
            Entry {
                program: Program::Noop,
                encoding: Encoding::AsWritten,
                own_errors: &[],
            },
            Entry {
                program: Program::Counter,
                encoding: INCREMENT,
                // `processCounter` refuses a read-only account and data that is not 8 bytes long
                // with `Err.invalidAccountData`.
                own_errors: &[
                    (INVALID_ACCOUNT_DATA, ErrorClass::ReadOnly),
                    (INVALID_ACCOUNT_DATA, ErrorClass::TooSmall),
                ],
            },
        ],
    },
    Entrant {
        name: "lean-svm-rust",
        source: "lean-svm",
        entries: &[
            Entry {
                program: Program::Noop,
                encoding: Encoding::AsWritten,
                own_errors: &[],
            },
            Entry {
                program: Program::Counter,
                encoding: INCREMENT,
                // `rust-counter` refuses a read-only account with `InvalidAccountData`.
                own_errors: &[(INVALID_ACCOUNT_DATA, ErrorClass::ReadOnly)],
            },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies RQ-VER-068.
    #[test]
    fn writes_an_instruction_as_written_or_after_its_tag() {
        assert_eq!(Encoding::AsWritten.encode(&[7, 8]), vec![7, 8]);
        assert_eq!(INCREMENT.encode(&[]), vec![1]);
        assert_eq!(Encoding::Prefixed(&[2]).encode(&[9]), vec![2, 9]);
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn gives_an_error_the_class_it_means_anywhere_and_those_the_entry_adds() {
        let counter = ENTRANTS[2].entries[1];
        assert_eq!(
            counter.classes(INVALID_ACCOUNT_DATA),
            vec![ErrorClass::ReadOnly, ErrorClass::TooSmall]
        );
        assert_eq!(
            counter.classes(InstructionError::Named("ArithmeticOverflow")),
            vec![ErrorClass::Overflow]
        );
        assert_eq!(counter.classes(PANIC), Vec::<ErrorClass>::new());
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn enters_each_program_at_most_once_per_entrant() {
        for entrant in ENTRANTS {
            let mut programs: Vec<Program> = entrant.entries.iter().map(|e| e.program).collect();
            programs.sort_unstable();
            programs.dedup();
            assert_eq!(programs.len(), entrant.entries.len(), "{}", entrant.name);
        }
    }
}
