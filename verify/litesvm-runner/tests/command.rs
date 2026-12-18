//! Runs the `simulate` command as a user would, and checks what it prints and how it exits.

use litesvm::LiteSVM;
use solana_address::Address;
use solana_loader_v3_interface::state::UpgradeableLoaderState;
use solana_sdk_ids::bpf_loader_upgradeable;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::str::FromStr;

const SIMULATE: &str = env!("CARGO_BIN_EXE_simulate");
const TRANSFER_REQUEST: &str = "tests/requests/token-transfer.request.jsonl";
const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const P_TOKEN_ELF_SHA256: &str = "53e587eee80c786bcfba1450397d92179a0f01def776d19fb4ddf690d64431cc";

fn scratch_folder(test: &str) -> io::Result<PathBuf> {
    let folder = std::env::temp_dir().join(format!("simulate-{test}-{}", std::process::id()));
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

fn input_line(program: &str, accounts: &[String]) -> String {
    let accounts = accounts.join(",");
    format!(
        r#"{{"kind":"input","program":"{program}","data":"","compute_unit_limit":"200000","accounts":[{accounts}]}}"#
    ) + "\n"
}

fn simulate(arguments: &[&str]) -> io::Result<Output> {
    Command::new(SIMULATE)
        .args(arguments)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
}

/// Verifies RQ-VER-018.
#[test]
fn prints_the_golden_trace_of_a_request_file() {
    let output = simulate(&[TRANSFER_REQUEST]).unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        include_str!("golden/token-transfer.jsonl")
    );
    assert_eq!(output.stderr, Vec::<u8>::new());
}

/// Verifies RQ-VER-046.
#[test]
fn prints_the_record_of_the_environment_it_runs_in() {
    let output = simulate(&["--environment"]).unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        include_str!("golden/environment.json")
    );
}

/// Verifies RQ-VER-018.
#[test]
fn prints_no_trace_and_says_which_line_is_wrong() {
    let output = simulate(&["tests/golden/token-transfer.jsonl"]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, Vec::<u8>::new());
    let expected =
        "simulate: tests/golden/token-transfer.jsonl: line 1: at byte 17: expected `program\":`\n";
    assert_eq!(String::from_utf8(output.stderr).unwrap(), expected);
}

/// Verifies RQ-VER-018.
#[test]
fn prints_its_usage_when_given_nothing_to_run() {
    let output = simulate(&[]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("simulate: usage: simulate <request.jsonl>")
    );
}

/// Verifies RQ-VER-018.
#[test]
fn refuses_a_program_argument_without_a_key_and_a_path() {
    let output = simulate(&[TRANSFER_REQUEST, "program.so"]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    let expected = "simulate: \"program.so\" is not <program-key>=<program.so> with a base58 key\n";
    assert_eq!(String::from_utf8(output.stderr).unwrap(), expected);
}

/// Verifies RQ-VER-018.
#[test]
fn deploys_a_program_given_on_the_command_line() {
    let token = Address::from_str(TOKEN).unwrap();
    let (program_data, _) =
        Address::find_program_address(&[token.as_ref()], &bpf_loader_upgradeable::ID);
    let data = LiteSVM::new().get_account(&program_data).unwrap().data;
    let elf = &data[UpgradeableLoaderState::size_of_programdata_metadata()..];
    let folder = scratch_folder("deploy").unwrap();
    let (elf_path, request_path) = (folder.join("program.so"), folder.join("request.jsonl"));
    let copy = Address::new_from_array([9; 32]);
    fs::write(&elf_path, elf).unwrap();
    fs::write(&request_path, input_line(&copy.to_string(), &[])).unwrap();
    let deployment = format!("{copy}={}", elf_path.display());
    let output = simulate(&[request_path.to_str().unwrap(), &deployment]).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    assert!(output.status.success());
    let trace = String::from_utf8(output.stdout).unwrap();
    let loader = bpf_loader_upgradeable::ID;
    let expected =
        format!(r#""program":"{copy}","loader":"{loader}","elf_sha256":"{P_TOKEN_ELF_SHA256}""#);
    assert!(trace.lines().next().unwrap().contains(&expected), "{trace}");
}

/// Verifies RQ-VER-018.
#[test]
fn refuses_more_keys_than_a_transaction_holds_without_a_panic() {
    let meta = |index: u16| {
        let mut bytes = [3; 32];
        bytes[..2].copy_from_slice(&index.to_le_bytes());
        let pubkey = Address::new_from_array(bytes);
        format!(r#"{{"pubkey":"{pubkey}","is_signer":false,"is_writable":true}}"#)
    };
    let metas: Vec<String> = (0..255).map(meta).collect();
    let folder = scratch_folder("keys").unwrap();
    let request_path = folder.join("request.jsonl");
    fs::write(&request_path, input_line(TOKEN, &metas)).unwrap();
    let output = simulate(&[request_path.to_str().unwrap()]).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(output.status.code(), Some(1));
    let expected =
        "simulate: the transaction would name 257 keys, more than 256: name fewer accounts\n";
    assert_eq!(String::from_utf8(output.stderr).unwrap(), expected);
}
