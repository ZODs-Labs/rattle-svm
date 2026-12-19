//! Faults planted in entries of our own making around real built programs: the gate must fail
//! each. The programs come from `verify/bench/build`, in the folder `RATTLE_SVM_BENCH` names.

use bench::{
    BenchmarkCase, Encoding, Entry, ErrorClass, InstructionError, Missed, Program, measure,
    read_cases,
};
use std::fs;
use std::path::{Path, PathBuf};

/// The program `verify/bench/build` built for `entrant`.
fn built(entrant: &str, program: Program) -> Result<Vec<u8>, String> {
    let bench = std::env::var_os("RATTLE_SVM_BENCH")
        .ok_or("RATTLE_SVM_BENCH names the folder that verify/bench/build filled")?;
    let path = PathBuf::from(bench)
        .join("built")
        .join(entrant)
        .join(format!("{}.so", program.name()));
    fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))
}

/// Every benchmark case of `program`, as `bench` reads them.
fn cases(program: Program) -> Result<Vec<BenchmarkCase>, String> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("specs");
    read_cases(&specs, program).map_err(|error| error.to_string())
}

fn missed_cases(missed: &[Missed]) -> Vec<&str> {
    missed.iter().map(|miss| miss.case.as_str()).collect()
}

/// lean-svm's Rust noop, entered as compare keys, skips that program's one check.
#[test]
#[ignore = "runs programs that verify/bench/build places in RATTLE_SVM_BENCH"]
fn fails_an_entry_that_skips_a_check() {
    let entry = Entry {
        program: Program::CompareKeys,
        encoding: Encoding::AsWritten,
        own_errors: &[(InstructionError::Custom(1), ErrorClass::WrongOwner)],
    };
    let elf = built("lean-svm-rust", Program::Noop).unwrap();
    let missed = measure(&entry, &cases(Program::CompareKeys).unwrap(), &elf).unwrap_err();
    assert_eq!(
        missed_cases(&missed),
        ["refuses-an-account-owned-by-another-key"]
    );
    assert_eq!(
        missed[0].reason,
        "the run succeeded, but the spec refuses this case as wrong-owner"
    );
}

/// Opcode 0 zeroes lean-svm's count where 1 adds one, so every success of the counter fails.
#[test]
#[ignore = "runs programs that verify/bench/build places in RATTLE_SVM_BENCH"]
fn fails_an_entry_whose_encoder_writes_the_wrong_instruction() {
    let wrong = Entry {
        program: Program::Counter,
        encoding: Encoding::Prefixed(&[0]),
        own_errors: &[(
            InstructionError::Named("InvalidAccountData"),
            ErrorClass::ReadOnly,
        )],
    };
    let elf = built("lean-svm-rust", Program::Counter).unwrap();
    let missed = measure(&wrong, &cases(Program::Counter).unwrap(), &elf).unwrap_err();
    let missed = missed_cases(&missed);
    for success in [
        "counts-an-account-passed-twice-once",
        "increments-a-count-followed-by-more-data",
        "increments-the-count",
    ] {
        assert!(missed.contains(&success), "{missed:?}");
    }
}

/// The program the faults above are planted around passes, so the gate caught only the faults.
#[test]
#[ignore = "runs programs that verify/bench/build places in RATTLE_SVM_BENCH"]
fn passes_the_same_program_with_the_right_encoder() {
    let right = Entry {
        program: Program::Counter,
        encoding: Encoding::Prefixed(&[1]),
        own_errors: &[(
            InstructionError::Named("InvalidAccountData"),
            ErrorClass::ReadOnly,
        )],
    };
    let elf = built("lean-svm-rust", Program::Counter).unwrap();
    let measured = measure(&right, &cases(Program::Counter).unwrap(), &elf);
    assert!(measured.is_ok(), "{measured:?}");
}
