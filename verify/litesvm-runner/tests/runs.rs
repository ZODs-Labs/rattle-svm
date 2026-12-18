//! Runs the Token and Associated Token Account programs that `LiteSVM` ships on the requests in
//! `tests/requests/`, and compares each trace with its golden file in `tests/golden/`.
//! The golden files were recorded in the environment of `golden/environment.json`.

use litesvm_runner::{LiteSvmRunner, environment};
use runner::{
    ComputeUnits, ErrorValue, Event, Fields, KeyedAccount, Outcome, Runner, Trace, read_request,
    render,
};
use std::error::Error;

/// Where a token account keeps its balance: after its mint and its owner, 32 bytes each.
const BALANCE: std::ops::Range<usize> = 64..72;

/// The Token program's numbers for its own errors.
const INSUFFICIENT_FUNDS: u64 = 1;
const OWNER_MISMATCH: u64 = 4;
const INVALID_INSTRUCTION: u64 = 12;

/// The system program's number for the error it gives when a funder cannot pay.
const FUNDER_CANNOT_PAY: u64 = 1;

const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const SYSTEM: &str = "11111111111111111111111111111111";

const RUNS: usize = 100;

struct Case {
    request: &'static str,
    golden: &'static str,
}

const TRANSFER: Case = Case {
    request: include_str!("requests/token-transfer.request.jsonl"),
    golden: include_str!("golden/token-transfer.jsonl"),
};
const TRANSFER_BEYOND_BALANCE: Case = Case {
    request: include_str!("requests/token-transfer-insufficient-funds.request.jsonl"),
    golden: include_str!("golden/token-transfer-insufficient-funds.jsonl"),
};
const TRANSFER_BY_ANOTHER_OWNER: Case = Case {
    request: include_str!("requests/token-transfer-wrong-owner.request.jsonl"),
    golden: include_str!("golden/token-transfer-wrong-owner.jsonl"),
};
const TRANSFER_TO_ITSELF: Case = Case {
    request: include_str!("requests/token-transfer-to-itself.request.jsonl"),
    golden: include_str!("golden/token-transfer-to-itself.jsonl"),
};
const TRANSFER_OF_ZERO: Case = Case {
    request: include_str!("requests/token-transfer-zero.request.jsonl"),
    golden: include_str!("golden/token-transfer-zero.jsonl"),
};
const TRANSFER_OF_EVERYTHING: Case = Case {
    request: include_str!("requests/token-transfer-maximum.request.jsonl"),
    golden: include_str!("golden/token-transfer-maximum.jsonl"),
};
const EMPTY_DATA: Case = Case {
    request: include_str!("requests/token-empty-data.request.jsonl"),
    golden: include_str!("golden/token-empty-data.jsonl"),
};
const OUT_OF_COMPUTE: Case = Case {
    request: include_str!("requests/token-transfer-out-of-compute.request.jsonl"),
    golden: include_str!("golden/token-transfer-out-of-compute.jsonl"),
};

const CREATE_ACCOUNT: Case = Case {
    request: include_str!("requests/ata-create.request.jsonl"),
    golden: include_str!("golden/ata-create.jsonl"),
};
const CREATE_ACCOUNT_UNFUNDED: Case = Case {
    request: include_str!("requests/ata-create-unfunded.request.jsonl"),
    golden: include_str!("golden/ata-create-unfunded.jsonl"),
};
const CONFLICTING_REPEATS: Case = Case {
    request: include_str!("requests/memo-conflicting-repeats.request.jsonl"),
    golden: include_str!("golden/memo-conflicting-repeats.jsonl"),
};

fn trace_of(case: &Case) -> Result<Trace, Box<dyn Error>> {
    Ok(LiteSvmRunner.run(&read_request(case.request)?, &[])?)
}

fn balances(accounts: &[KeyedAccount]) -> Vec<Option<u64>> {
    let balance = |keyed: &KeyedAccount| {
        keyed
            .account
            .data
            .get(BALANCE)?
            .try_into()
            .ok()
            .map(u64::from_le_bytes)
    };
    accounts.iter().map(balance).collect()
}

fn finish(trace: &Trace) -> Option<&[KeyedAccount]> {
    match &trace.outcome {
        Outcome::Success { finish } => Some(finish),
        Outcome::Failure { .. } => None,
    }
}

fn error(trace: &Trace) -> Option<&ErrorValue> {
    match &trace.outcome {
        Outcome::Failure { error } => Some(error),
        Outcome::Success { .. } => None,
    }
}

fn calls(trace: &Trace) -> Vec<String> {
    let call = |event: &Event| match event {
        Event::Invoke(invoke) => Some(format!("{} {}", invoke.depth.0, invoke.program)),
        Event::Log(_) => None,
    };
    trace.events.iter().filter_map(call).collect()
}

fn logs(trace: &Trace) -> Vec<&str> {
    let logged = trace.events.iter().filter_map(|event| match event {
        Event::Log(log) => Some(log.text.as_str()),
        Event::Invoke(_) => None,
    });
    logged.collect()
}

fn instruction_error(error: ErrorValue) -> ErrorValue {
    ErrorValue::Variant {
        name: "InstructionError",
        fields: Fields::Tuple(vec![ErrorValue::Integer(0), error]),
    }
}

fn custom(code: u64) -> ErrorValue {
    ErrorValue::Variant {
        name: "Custom",
        fields: Fields::Newtype(Box::new(ErrorValue::Integer(code))),
    }
}

/// Verifies RQ-VER-018, RQ-VER-019.
#[test]
fn the_token_program_moves_tokens_and_the_trace_shows_both_balances() {
    let trace = trace_of(&TRANSFER).unwrap();
    assert_eq!(render(&trace), TRANSFER.golden);
    assert_eq!(balances(&trace.accounts[..2]), [Some(1_000_000), Some(0)]);
    assert_eq!(
        balances(&finish(&trace).unwrap()[..2]),
        [Some(750_000), Some(250_000)]
    );
}

/// Verifies RQ-VER-019.
#[test]
fn a_program_that_logs_nothing_gives_no_log_lines() {
    let trace = trace_of(&TRANSFER).unwrap();
    assert_eq!(trace.events, Vec::new());
    assert!(!TRANSFER.golden.contains(r#"{"kind":"log""#));
}

/// Verifies RQ-VER-020.
#[test]
fn a_transfer_beyond_the_balance_names_the_runtimes_error() {
    let trace = trace_of(&TRANSFER_BEYOND_BALANCE).unwrap();
    assert_eq!(render(&trace), TRANSFER_BEYOND_BALANCE.golden);
    assert_eq!(
        error(&trace),
        Some(&instruction_error(custom(INSUFFICIENT_FUNDS)))
    );
    assert!(finish(&trace).is_none());
}

/// Verifies RQ-VER-020.
#[test]
fn a_transfer_signed_by_another_owner_names_the_runtimes_error() {
    let trace = trace_of(&TRANSFER_BY_ANOTHER_OWNER).unwrap();
    assert_eq!(render(&trace), TRANSFER_BY_ANOTHER_OWNER.golden);
    assert_eq!(
        error(&trace),
        Some(&instruction_error(custom(OWNER_MISMATCH)))
    );
}

/// Verifies RQ-VER-019.
#[test]
fn an_account_passed_twice_has_one_state_line_and_both_places_in_the_input() {
    let trace = trace_of(&TRANSFER_TO_ITSELF).unwrap();
    assert_eq!(render(&trace), TRANSFER_TO_ITSELF.golden);
    assert_eq!(trace.input.accounts[0], trace.input.accounts[1]);
    assert_eq!((trace.input.accounts.len(), trace.accounts.len()), (3, 2));
    assert_eq!(balances(&finish(&trace).unwrap()[..1]), [Some(1_000_000)]);
}

/// Verifies RQ-VER-019.
#[test]
fn a_transfer_of_zero_leaves_both_balances() {
    let trace = trace_of(&TRANSFER_OF_ZERO).unwrap();
    assert_eq!(render(&trace), TRANSFER_OF_ZERO.golden);
    assert_eq!(
        balances(&finish(&trace).unwrap()[..2]),
        [Some(1_000_000), Some(0)]
    );
}

/// Verifies RQ-VER-019, RQ-VER-021.
#[test]
fn a_transfer_of_the_largest_amount_is_written_exactly() {
    let trace = trace_of(&TRANSFER_OF_EVERYTHING).unwrap();
    assert_eq!(render(&trace), TRANSFER_OF_EVERYTHING.golden);
    assert_eq!(balances(&trace.accounts[..2]), [Some(u64::MAX), Some(0)]);
    assert_eq!(
        balances(&finish(&trace).unwrap()[..2]),
        [Some(0), Some(u64::MAX)]
    );
}

/// Verifies RQ-VER-020.
#[test]
fn empty_instruction_data_names_the_runtimes_error() {
    let trace = trace_of(&EMPTY_DATA).unwrap();
    assert_eq!(render(&trace), EMPTY_DATA.golden);
    assert_eq!(trace.input.data, Vec::<u8>::new());
    assert_eq!(
        error(&trace),
        Some(&instruction_error(custom(INVALID_INSTRUCTION)))
    );
}

/// Verifies RQ-VER-020.
#[test]
fn a_program_out_of_compute_units_fails_having_used_them_all() {
    let trace = trace_of(&OUT_OF_COMPUTE).unwrap();
    assert_eq!(render(&trace), OUT_OF_COMPUTE.golden);
    let failed = ErrorValue::Variant {
        name: "ProgramFailedToComplete",
        fields: Fields::Unit,
    };
    assert_eq!(error(&trace), Some(&instruction_error(failed)));
    assert_eq!(
        (trace.compute_units, trace.input.compute_unit_limit),
        (ComputeUnits(10), ComputeUnits(10))
    );
}

/// Verifies RQ-VER-019, RQ-VER-040.
#[test]
fn a_program_that_calls_others_has_each_call_where_the_runtime_logged_it() {
    let trace = trace_of(&CREATE_ACCOUNT).unwrap();
    assert_eq!(render(&trace), CREATE_ACCOUNT.golden);
    let token = format!("2 {TOKEN}");
    assert_eq!(
        calls(&trace),
        [token.clone(), format!("2 {SYSTEM}"), token.clone(), token]
    );
    let returned = format!("Program return: {TOKEN} ");
    assert_eq!(
        logs(&trace)
            .iter()
            .filter(|text| text.starts_with(&returned))
            .count(),
        1
    );
    assert!(matches!(trace.outcome, Outcome::Success { .. }));
}

/// Verifies RQ-VER-020, RQ-VER-040.
#[test]
fn a_call_that_fails_inside_the_callee_is_traced_and_fails_the_run() {
    let trace = trace_of(&CREATE_ACCOUNT_UNFUNDED).unwrap();
    assert_eq!(render(&trace), CREATE_ACCOUNT_UNFUNDED.golden);
    assert_eq!(calls(&trace), [format!("2 {TOKEN}"), format!("2 {SYSTEM}")]);
    assert_eq!(
        error(&trace),
        Some(&instruction_error(custom(FUNDER_CANNOT_PAY)))
    );
    assert!(finish(&trace).is_none());
}

/// Verifies RQ-VER-019.
#[test]
fn a_repeated_account_keeps_the_flags_given_while_the_program_sees_them_merged() {
    let trace = trace_of(&CONFLICTING_REPEATS).unwrap();
    assert_eq!(render(&trace), CONFLICTING_REPEATS.golden);
    let places = &trace.input.accounts;
    assert_eq!(
        (places[0].pubkey, places[0].is_signer),
        (places[1].pubkey, false)
    );
    assert!(places[1].is_signer);
    assert_eq!(trace.accounts.len(), 1);
    let signed = format!("Program log: {}", places[0].pubkey);
    assert_eq!(
        logs(&trace)[..2],
        ["Program log: Signed by:", signed.as_str()]
    );
}

/// Verifies RQ-VER-021.
#[test]
fn the_same_request_gives_the_same_bytes_every_time() {
    let request = read_request(TRANSFER.request).unwrap();
    for run in 0..RUNS {
        assert_eq!(
            render(&LiteSvmRunner.run(&request, &[]).unwrap()),
            TRANSFER.golden,
            "run {run}"
        );
    }
}

/// Verifies RQ-VER-046.
#[test]
fn the_golden_traces_were_recorded_in_this_environment() {
    assert_eq!(
        format!("{}\n", environment()),
        include_str!("golden/environment.json")
    );
}
