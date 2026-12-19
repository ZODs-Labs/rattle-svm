//! `cross-check`: runs the first benchmark case of the first measured entry of each group in a
//! benchmark record through Mollusk's bencher, and compares the compute units it reports with the
//! runner's (ADR-0018's details, section 4). Mollusk runs the Agave crates of `verify/Cargo.lock`,
//! as the runner does, with the runner's mainnet feature list and compute budget. It reads the
//! record, the build's manifest and the case as data, so it shares no code with the benchmark.
//!
//! Usage: `cross-check <record.json> <built folder>`, as `docs/bench.md` describes.

use agave_feature_set::raise_cpi_nesting_limit_to_8;
use litesvm::LiteSVM;
use mollusk_svm::Mollusk;
use mollusk_svm::program::ProgramCache;
use mollusk_svm::program::loader_keys::LOADER_V3;
use mollusk_svm_bencher::MolluskComputeUnitBencher;
use serde_json::Value;
use solana_account::Account;
use solana_address::Address;
use solana_compute_budget::compute_budget::ComputeBudget;
use solana_instruction::{AccountMeta, Instruction};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;
use std::{fmt, fs};

const GROUPS: [&str; 2] = ["micro", "core"];
const HEX: &[u8; 16] = b"0123456789abcdef";

/// One case the runner measured, as the record gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Measured {
    group: String,
    entrant: String,
    commit: String,
    program: String,
    case: String,
    data: Vec<u8>,
    compute_units: u64,
}

/// One instruction to run, as a benchmark case's request file gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Run {
    instruction: Instruction,
    accounts: Vec<(Address, Account)>,
    compute_unit_limit: u64,
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match cross_check(&arguments) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("cross-check: {error}");
            ExitCode::FAILURE
        }
    }
}

fn cross_check(arguments: &[String]) -> Result<bool, Error> {
    let [record, built] = arguments else {
        return Err(Error::Usage);
    };
    let record: Value = serde_json::from_str(&read_text(Path::new(record))?)
        .map_err(|error| Error::Record(error.to_string()))?;
    let runtime = record["runtime"]["release"]
        .as_str()
        .unwrap_or("an unnamed runtime");
    let mut all_equal = true;
    for group in GROUPS {
        let measured = first_measured(&record, group).ok_or(Error::NoEntry(group))?;
        let mollusk_units = run_in_mollusk(&measured, Path::new(built))?;
        let equal = mollusk_units == measured.compute_units;
        all_equal &= equal;
        println!(
            "{group} {} {} {}: the runner on {runtime} gave {}, Mollusk's bencher on the same crates gave {mollusk_units}: {}",
            measured.entrant,
            measured.program,
            measured.case,
            measured.compute_units,
            if equal { "equal" } else { "different" }
        );
    }
    Ok(all_equal)
}

/// The compute units Mollusk's bencher gives for `measured`'s benchmark case, on the `.so` the build
/// wrote for it.
fn run_in_mollusk(measured: &Measured, built: &Path) -> Result<u64, Error> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../specs");
    let request = specs
        .join(&measured.program)
        .join(format!("{}.request.jsonl", measured.case));
    let run = read_request(&read_text(&request)?, measured.data.clone())?;
    let folder = built.join(&measured.entrant);
    let file = format!("{}.so", measured.program);
    let elf_path = folder.join(&file);
    let elf = fs::read(&elf_path).map_err(|error| Error::Read(elf_path, error.to_string()))?;
    check_build(
        &read_text(&folder.join("manifest"))?,
        &file,
        &elf,
        &measured.commit,
    )?;
    bench(&run, &elf)
}

/// Whether the manifest names `commit` and gives `elf`'s SHA-256 for `file`.
fn check_build(manifest: &str, file: &str, elf: &[u8], commit: &str) -> Result<(), Error> {
    let sha256: String = solana_sha256_hasher::hash(elf)
        .to_bytes()
        .iter()
        .flat_map(|byte| [HEX[usize::from(byte >> 4)], HEX[usize::from(byte & 0xf)]])
        .map(char::from)
        .collect();
    let lines: Vec<&str> = manifest.lines().collect();
    if !lines.contains(&format!("commit {commit}").as_str()) {
        return Err(Error::Build(format!(
            "the manifest names another commit than {commit}"
        )));
    }
    if !lines.contains(&format!("so {file} {sha256}").as_str()) {
        return Err(Error::Build(format!(
            "{file} has SHA-256 {sha256}, which the manifest does not give it"
        )));
    }
    Ok(())
}

/// The first case of the first measured entry of `group` in a record.
fn first_measured(record: &Value, group: &str) -> Option<Measured> {
    let entry = record["entries"].as_array()?.iter().find(|entry| {
        entry["group"].as_str() == Some(group) && entry["verdict"].as_str() == Some("measured")
    })?;
    let case = entry["cases"]
        .as_array()?
        .iter()
        .find(|case| case["compute_units"].is_string())?;
    Some(Measured {
        group: group.to_owned(),
        entrant: entry["entrant"].as_str()?.to_owned(),
        commit: entry["source"]["commit"].as_str()?.to_owned(),
        program: entry["program"].as_str()?.to_owned(),
        case: case["case"].as_str()?.to_owned(),
        data: read_hex(case["data"].as_str()?)?,
        compute_units: case["compute_units"].as_str()?.parse().ok()?,
    })
}

/// The instruction and the account states of a request file, with `data` as the instruction data.
fn read_request(text: &str, data: Vec<u8>) -> Result<Run, Error> {
    let mut lines = text.lines().map(serde_json::from_str::<Value>);
    let input = lines
        .next()
        .and_then(Result::ok)
        .ok_or_else(|| Error::Request("no input line".to_owned()))?;
    let program = key(&input["program"])?;
    let compute_unit_limit = input["compute_unit_limit"]
        .as_str()
        .and_then(|text| text.parse().ok())
        .ok_or_else(|| Error::Request("compute_unit_limit is not a decimal string".to_owned()))?;
    let metas = input["accounts"]
        .as_array()
        .ok_or_else(|| Error::Request("the input line has no accounts".to_owned()))?
        .iter()
        .map(meta)
        .collect::<Result<Vec<_>, _>>()?;
    let mut states = Vec::new();
    for line in lines {
        let line = line.map_err(|error| Error::Request(error.to_string()))?;
        states.push((key(&line["pubkey"])?, account(&line)?));
    }
    let mut accounts: Vec<(Address, Account)> = Vec::new();
    for meta in &metas {
        if accounts.iter().all(|(pubkey, _)| *pubkey != meta.pubkey) {
            let state = states.iter().find(|(pubkey, _)| *pubkey == meta.pubkey);
            accounts.push((
                meta.pubkey,
                state.map_or_default(|(_, state)| state.clone()),
            ));
        }
    }
    Ok(Run {
        instruction: Instruction {
            program_id: program,
            accounts: metas,
            data,
        },
        accounts,
        compute_unit_limit,
    })
}

fn meta(value: &Value) -> Result<AccountMeta, Error> {
    Ok(AccountMeta {
        pubkey: key(&value["pubkey"])?,
        is_signer: value["is_signer"]
            .as_bool()
            .ok_or_else(|| Error::Request("is_signer".to_owned()))?,
        is_writable: value["is_writable"]
            .as_bool()
            .ok_or_else(|| Error::Request("is_writable".to_owned()))?,
    })
}

fn account(line: &Value) -> Result<Account, Error> {
    let number = |name: &str| {
        line[name]
            .as_str()
            .and_then(|text| text.parse::<u64>().ok())
            .ok_or_else(|| Error::Request(format!("{name} is not a decimal string")))
    };
    Ok(Account {
        lamports: number("lamports")?,
        data: line["data"]
            .as_str()
            .and_then(read_hex)
            .ok_or_else(|| Error::Request("data".to_owned()))?,
        owner: key(&line["owner"])?,
        executable: line["executable"]
            .as_bool()
            .ok_or_else(|| Error::Request("executable".to_owned()))?,
        rent_epoch: number("rent_epoch")?,
    })
}

fn key(value: &Value) -> Result<Address, Error> {
    value
        .as_str()
        .and_then(|text| Address::from_str(text).ok())
        .ok_or_else(|| Error::Request(format!("{value} is not a base58 key")))
}

fn read_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok())
        .collect()
}

/// Runs one instruction in Mollusk's bencher and reads its compute units back from the table it
/// writes, in a folder of its own.
fn bench(run: &Run, elf: &[u8]) -> Result<u64, Error> {
    let features = LiteSVM::mainnet_feature_set();
    let nesting = features.is_active(&raise_cpi_nesting_limit_to_8::ID);
    let mut mollusk = Mollusk::default();
    // Mollusk turns every feature on, and the program cache takes its features and budget when it
    // is made; the runner sets the budget so (`litesvm-runner`, `runtime`).
    mollusk.feature_set = features.runtime_features();
    mollusk.compute_budget = ComputeBudget {
        compute_unit_limit: run.compute_unit_limit,
        ..ComputeBudget::new_with_defaults(nesting)
    };
    mollusk.program_cache = ProgramCache::new(&mollusk.feature_set, &mollusk.compute_budget, false);
    mollusk.add_program_with_loader_and_elf(&run.instruction.program_id, &LOADER_V3, elf);
    let folder = std::env::temp_dir().join(format!("cross-check-{}", std::process::id()));
    let out = folder.to_string_lossy().into_owned();
    MolluskComputeUnitBencher::new(mollusk)
        .bench(("case", &run.instruction, &run.accounts))
        .out_dir(&out)
        .execute();
    let table = folder.join("compute_units.md");
    let units = read_bench_row(&read_text(&table)?, "case");
    fs::remove_dir_all(&folder).map_err(|error| Error::Read(folder.clone(), error.to_string()))?;
    units.ok_or(Error::BenchTable(table))
}

/// The compute units of the row named `name` in the bencher's table: `| <name> | <units> | ... |`.
fn read_bench_row(table: &str, name: &str) -> Option<u64> {
    table.lines().find_map(|line| {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        match cells[..] {
            ["", row, units, ..] if row == name => units.parse().ok(),
            _ => None,
        }
    })
}

fn read_text(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|error| Error::Read(path.to_path_buf(), error.to_string()))
}

#[derive(Debug)]
enum Error {
    Usage,
    Read(PathBuf, String),
    Record(String),
    Request(String),
    NoEntry(&'static str),
    BenchTable(PathBuf),
    Build(String),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => formatter.write_str(
                "usage: cross-check <record.json> <built folder>: a record of the bench command, and the folder verify/bench/build wrote",
            ),
            Self::Read(path, reason) => write!(formatter, "cannot read {}: {reason}", path.display()),
            Self::Record(reason) => write!(formatter, "the record is not JSON: {reason}"),
            Self::Request(reason) => write!(formatter, "the case's request file: {reason}"),
            Self::NoEntry(group) => write!(formatter, "the record has no measured entry of the {group} group"),
            Self::BenchTable(path) => write!(formatter, "{} has no row for the case", path.display()),
            Self::Build(reason) => write!(formatter, "the build does not match: {reason}; run verify/bench/build again"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies RQ-VER-070.
    #[test]
    fn finds_the_first_case_with_a_cost_of_the_first_measured_entry_of_a_group() {
        let record: Value = serde_json::from_str(
            r#"{"entries":[
                {"entrant":"a","program":"log","group":"micro","verdict":"failing"},
                {"entrant":"b","program":"log","group":"micro","verdict":"measured",
                 "source":{"commit":"c0"},
                 "cases":[{"case":"faults","data":"","ending":"meter emptied by a VM fault"},
                          {"case":"logs","data":"01ff","compute_units":"104"}]}]}"#,
        )
        .unwrap();
        assert_eq!(
            first_measured(&record, "micro"),
            Some(Measured {
                group: "micro".to_owned(),
                entrant: "b".to_owned(),
                commit: "c0".to_owned(),
                program: "log".to_owned(),
                case: "logs".to_owned(),
                data: vec![1, 0xff],
                compute_units: 104,
            })
        );
        assert_eq!(first_measured(&record, "core"), None);
    }

    /// Verifies RQ-VER-070.
    #[test]
    fn reads_a_request_with_an_account_named_twice_once() {
        let text = concat!(
            r#"{"kind":"input","program":"k7FaK87WHGVXzkaoHb7CdVPgkKDQhZ29VLDeBVbDfYn","data":"","compute_unit_limit":"200000","accounts":[{"pubkey":"8qbHbw2BbbTHBW1sbeqakYXVKRQM8Ne7pLK7m6CVfeR","is_signer":false,"is_writable":true},{"pubkey":"8qbHbw2BbbTHBW1sbeqakYXVKRQM8Ne7pLK7m6CVfeR","is_signer":false,"is_writable":true}]}"#,
            "\n",
            r#"{"kind":"account","pubkey":"8qbHbw2BbbTHBW1sbeqakYXVKRQM8Ne7pLK7m6CVfeR","lamports":"1000000000","owner":"k7FaK87WHGVXzkaoHb7CdVPgkKDQhZ29VLDeBVbDfYn","executable":false,"rent_epoch":"18446744073709551615","data":"0500000000000000"}"#,
            "\n"
        );
        let run = read_request(text, vec![1]).unwrap();
        assert_eq!(run.instruction.data, vec![1]);
        assert_eq!(run.instruction.accounts.len(), 2);
        assert_eq!(run.compute_unit_limit, 200_000);
        assert_eq!(run.accounts.len(), 1);
        assert_eq!(run.accounts[0].1.data, vec![5, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(run.accounts[0].1.lamports, 1_000_000_000);
    }

    /// Verifies RQ-VER-070.
    #[test]
    fn refuses_a_build_whose_program_or_commit_differs() {
        let empty_sha256 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let manifest = format!("entrant e\ncommit c0\nso log.so {empty_sha256}\n");
        assert!(check_build(&manifest, "log.so", b"", "c0").is_ok());
        assert!(matches!(
            check_build(&manifest, "log.so", b"x", "c0"),
            Err(Error::Build(_))
        ));
        assert!(matches!(
            check_build(&manifest, "log.so", b"", "c1"),
            Err(Error::Build(_))
        ));
    }

    /// Verifies RQ-VER-070.
    #[test]
    fn reads_the_units_of_a_row_of_the_bench_table() {
        let table = "#### header\n\n| Name | CUs | Delta |\n|------|------|-------|\n| case | 105 | - new - |\n";
        assert_eq!(read_bench_row(table, "case"), Some(105));
        assert_eq!(read_bench_row(table, "other"), None);
    }

    /// Verifies RQ-VER-070.
    #[test]
    fn reads_hex_and_refuses_odd_or_foreign_digits() {
        assert_eq!(read_hex(""), Some(Vec::new()));
        assert_eq!(read_hex("00ff"), Some(vec![0, 255]));
        assert_eq!(read_hex("0"), None);
        assert_eq!(read_hex("zz"), None);
    }
}
