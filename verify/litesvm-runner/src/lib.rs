//! Runs programs in `LiteSVM` behind the Runner port, set up as ADR-0006 decides.

mod environment;
mod program;

pub use environment::{Environment, environment};

use agave_feature_set::raise_cpi_nesting_limit_to_8;
use litesvm::LiteSVM;
use litesvm::types::{FailedTransactionMetadata, TransactionMetadata};
use runner::{
    ComputeUnits, Depth, Input, Invoke, KeyedAccount, Outcome, PairingError, Program, Request,
    Runner, Trace, Unrepresentable,
};
use solana_account::Account;
use solana_address::Address;
use solana_compute_budget::compute_budget::ComputeBudget;
use solana_compute_budget::compute_budget_limits::MAX_COMPUTE_UNIT_LIMIT;
use solana_instruction::AccountMeta;
use solana_message::Message;
use solana_message::inner_instruction::InnerInstruction;
use solana_sdk_ids::{
    bpf_loader, bpf_loader_deprecated, bpf_loader_upgradeable, loader_v4, native_loader,
    system_program, sysvar,
};
use solana_transaction::Transaction;
use solana_transaction_error::TransactionError;
use std::collections::BTreeSet;
use std::fmt;

/// The account that pays the fee of every run. It belongs to the runner, so no request may name it.
pub const FEE_PAYER: Address = Address::new_from_array([0xfe; 32]);

/// Far more than any fee, so that no run fails for want of one.
const FEE_PAYER_LAMPORTS: u64 = 1_000_000_000_000_000;

/// A compiled instruction names its accounts by one-byte indexes into the transaction's keys, and
/// compiling more keys panics (`solana-message` 4.6.0, `src/legacy.rs` and `src/compiled_keys.rs`).
const MOST_TRANSACTION_KEYS: usize = 256;

/// The message header counts the signers in one byte (`solana-message` 4.6.0, `src/compiled_keys.rs`).
const MOST_TRANSACTION_SIGNERS: usize = 255;

/// `LiteSVM` caches these owners' accounts on load, so an account line over one goes unseen (litesvm 0.18.4, `accounts_db.rs`).
const RUNTIME_OWNERS: [Address; 6] = [
    bpf_loader_deprecated::ID,
    bpf_loader::ID,
    bpf_loader_upgradeable::ID,
    loader_v4::ID,
    native_loader::ID,
    sysvar::ID,
];

/// The first runner: `LiteSVM` with its mainnet feature list, no log limit, and signatures not checked.
#[derive(Debug, Clone, Copy, Default)]
pub struct LiteSvmRunner;

/// Why a run in `LiteSVM` gave no trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunError {
    /// The request names the runner's own fee payer.
    FeePayerNamed,
    /// The instruction, its program and the fee payer name more keys than a transaction can hold.
    TooManyKeys {
        /// The number of keys.
        keys: usize,
    },
    /// The instruction's signers and the fee payer are more than a transaction can count.
    TooManySigners {
        /// The number of signers.
        signers: usize,
    },
    /// The request asks for more compute units than any validator runs an instruction with.
    ComputeUnitLimitTooHigh {
        /// The limit the request asks for.
        limit: u64,
    },
    /// The request gives a state for a program, its program data or a sysvar, which only the
    /// runtime and the loaders may set.
    RuntimeAccount {
        /// The account.
        pubkey: Address,
    },
    /// `LiteSVM` refused an account state.
    SetAccount {
        /// The account.
        pubkey: Address,
        /// `LiteSVM`'s reason.
        reason: String,
    },
    /// `LiteSVM` refused to deploy a program.
    Deploy {
        /// The program's key.
        program: Address,
        /// `LiteSVM`'s reason.
        reason: String,
    },
    /// No account is held at the instruction's program.
    NotDeployed {
        /// The program's key.
        program: Address,
    },
    /// The instruction's program is not executable, or is not owned by a loader of ELF programs.
    NotAProgram {
        /// The program's key.
        program: Address,
        /// The account's owner.
        owner: Address,
    },
    /// The program's data account, which holds its ELF, is missing or too short.
    UnreadableProgram {
        /// The program's key.
        program: Address,
    },
    /// The ELF read back for the program is not the code that the runtime loaded for it.
    UnloadedCode {
        /// The program's key.
        program: Address,
    },
    /// A call the runtime recorded names an account by an index past the transaction's keys.
    UnknownAccountIndex {
        /// The index.
        index: u8,
    },
    /// The runtime's log and its recorded calls do not describe one run.
    Pairing(PairingError),
    /// The runtime's error has no shape in the trace format.
    Unrepresentable(Unrepresentable),
    /// A failed run left an account in another state than before it.
    FailedRunChangedAccount {
        /// The account.
        pubkey: Address,
    },
}

impl Runner for LiteSvmRunner {
    type Error = RunError;

    fn run(&self, request: &Request, programs: &[Program]) -> Result<Trace, RunError> {
        let instruction = request.instruction();
        let keys = distinct_keys(&instruction.accounts);
        check_keys(request, programs, &keys)?;
        check_compute_unit_limit(request.compute_unit_limit())?;
        let mut svm = runtime(request.compute_unit_limit())?;
        deploy(&mut svm, programs)?;
        check_states(&svm, request.accounts())?;
        set_states(&mut svm, request.accounts())?;
        let code = program::code_of(&svm, instruction.program_id)?;
        program::check_loaded(&svm, instruction.program_id, &code)?;
        let accounts = states(&svm, &keys);
        let message = Message::new_with_blockhash(
            std::slice::from_ref(instruction),
            Some(&FEE_PAYER),
            &svm.latest_blockhash(),
        );
        let transaction_keys = message.account_keys.clone();
        let (meta, failure) = match svm.send_transaction(Transaction::new_unsigned(message)) {
            Ok(meta) => (meta, None),
            Err(FailedTransactionMetadata { err, meta }) => (meta, Some(err)),
        };
        let calls = recorded_calls(&meta, &transaction_keys)?;
        let events = runner::read_log(&meta.logs, calls, instruction.program_id)
            .map_err(RunError::Pairing)?;
        let finals = states(&svm, &keys);
        let outcome = outcome(failure, &accounts, finals, &transaction_keys)?;
        let input = Input {
            program: instruction.program_id,
            loader: code.loader,
            elf_sha256: code.elf_sha256(),
            data: instruction.data.clone(),
            compute_unit_limit: request.compute_unit_limit(),
            accounts: instruction.accounts.clone(),
        };
        let compute_units = ComputeUnits(meta.compute_units_consumed);
        Ok(Trace {
            input,
            accounts,
            events,
            outcome,
            compute_units,
        })
    }
}

fn runtime(limit: ComputeUnits) -> Result<LiteSVM, RunError> {
    let svm = LiteSVM::new()
        .with_sigverify(false)
        .with_log_bytes_limit(None);
    let nesting = LiteSVM::mainnet_feature_set().is_active(&raise_cpi_nesting_limit_to_8::ID);
    let budget = ComputeBudget {
        compute_unit_limit: limit.0,
        ..ComputeBudget::new_with_defaults(nesting)
    };
    let mut svm = svm.with_compute_budget(budget);
    let payer = Account {
        lamports: FEE_PAYER_LAMPORTS,
        owner: system_program::ID,
        ..Account::default()
    };
    svm.set_account(FEE_PAYER, payer)
        .map_err(|error| RunError::SetAccount {
            pubkey: FEE_PAYER,
            reason: error.to_string(),
        })?;
    Ok(svm)
}

fn check_keys(request: &Request, programs: &[Program], keys: &[Address]) -> Result<(), RunError> {
    let program = request.instruction().program_id;
    let deployed = programs.iter().map(|deployment| &deployment.key);
    if keys
        .iter()
        .chain([&program])
        .chain(deployed)
        .any(|key| *key == FEE_PAYER)
    {
        return Err(RunError::FeePayerNamed);
    }
    let transaction_keys = keys
        .iter()
        .chain([&program, &FEE_PAYER])
        .collect::<BTreeSet<_>>()
        .len();
    if transaction_keys > MOST_TRANSACTION_KEYS {
        return Err(RunError::TooManyKeys {
            keys: transaction_keys,
        });
    }
    let signers = request
        .instruction()
        .accounts
        .iter()
        .filter(|meta| meta.is_signer)
        .map(|meta| meta.pubkey)
        .chain([FEE_PAYER])
        .collect::<BTreeSet<_>>()
        .len();
    if signers > MOST_TRANSACTION_SIGNERS {
        return Err(RunError::TooManySigners { signers });
    }
    Ok(())
}

fn deploy(svm: &mut LiteSVM, programs: &[Program]) -> Result<(), RunError> {
    for program in programs {
        svm.add_program(program.key, &program.elf)
            .map_err(|error| RunError::Deploy {
                program: program.key,
                reason: error.to_string(),
            })?;
    }
    Ok(())
}

/// A validator lowers a larger limit to this one (`solana-program-runtime` 4.3.2 and Agave v4.5.0, `execution_budget.rs`).
fn check_compute_unit_limit(limit: ComputeUnits) -> Result<(), RunError> {
    if limit.0 > u64::from(MAX_COMPUTE_UNIT_LIMIT) {
        return Err(RunError::ComputeUnitLimitTooHigh { limit: limit.0 });
    }
    Ok(())
}

fn check_states(svm: &LiteSVM, accounts: &[KeyedAccount]) -> Result<(), RunError> {
    let is_runtime_account =
        |account: &Account| account.executable || RUNTIME_OWNERS.contains(&account.owner);
    for keyed in accounts {
        let held = svm.get_account(&keyed.pubkey);
        if is_runtime_account(&keyed.account) || held.as_ref().is_some_and(is_runtime_account) {
            return Err(RunError::RuntimeAccount {
                pubkey: keyed.pubkey,
            });
        }
    }
    Ok(())
}

fn set_states(svm: &mut LiteSVM, accounts: &[KeyedAccount]) -> Result<(), RunError> {
    for keyed in accounts {
        svm.set_account(keyed.pubkey, keyed.account.clone())
            .map_err(|error| RunError::SetAccount {
                pubkey: keyed.pubkey,
                reason: error.to_string(),
            })?;
    }
    Ok(())
}

fn recorded_calls(meta: &TransactionMetadata, keys: &[Address]) -> Result<Vec<Invoke>, RunError> {
    let recorded = meta
        .inner_instructions
        .first()
        .map_or(&[][..], Vec::as_slice);
    recorded.iter().map(|inner| call(inner, keys)).collect()
}

fn call(inner: &InnerInstruction, keys: &[Address]) -> Result<Invoke, RunError> {
    let instruction = &inner.instruction;
    let accounts = instruction
        .accounts
        .iter()
        .map(|index| key_at(keys, *index));
    Ok(Invoke {
        depth: Depth(inner.stack_height),
        program: key_at(keys, instruction.program_id_index)?,
        accounts: accounts.collect::<Result<_, _>>()?,
        data: instruction.data.clone(),
    })
}

fn key_at(keys: &[Address], index: u8) -> Result<Address, RunError> {
    keys.get(usize::from(index))
        .copied()
        .ok_or(RunError::UnknownAccountIndex { index })
}

/// In the order each first appears, which the trace format sets for its account lines.
fn distinct_keys(metas: &[AccountMeta]) -> Vec<Address> {
    let mut seen = BTreeSet::new();
    metas
        .iter()
        .map(|meta| meta.pubkey)
        .filter(|pubkey| seen.insert(*pubkey))
        .collect()
}

/// A key the runtime holds nothing for is written as an empty account, as the trace format says.
fn states(svm: &LiteSVM, keys: &[Address]) -> Vec<KeyedAccount> {
    let state = |pubkey: &Address| KeyedAccount {
        pubkey: *pubkey,
        account: svm.get_account(pubkey).unwrap_or_default(),
    };
    keys.iter().map(state).collect()
}

fn outcome(
    failure: Option<TransactionError>,
    before: &[KeyedAccount],
    after: Vec<KeyedAccount>,
    transaction_keys: &[Address],
) -> Result<Outcome, RunError> {
    let Some(error) = failure else {
        return Ok(Outcome::Success { finish: after });
    };
    if let Some(changed) = first_change(before, &after) {
        return Err(RunError::FailedRunChangedAccount { pubkey: changed });
    }
    let error = runner::error_value(&error, transaction_keys).map_err(RunError::Unrepresentable)?;
    Ok(Outcome::Failure { error })
}

fn first_change(before: &[KeyedAccount], after: &[KeyedAccount]) -> Option<Address> {
    before
        .iter()
        .zip(after)
        .find(|(old, new)| old != new)
        .map(|(old, _)| old.pubkey)
}

impl fmt::Display for RunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FeePayerNamed => write!(
                formatter,
                "the request names {FEE_PAYER}, the runner's own fee payer: use another key"
            ),
            Self::TooManyKeys { keys } => {
                write!(
                    formatter,
                    "the transaction would name {keys} keys, more than {MOST_TRANSACTION_KEYS}: name fewer accounts"
                )
            }
            Self::TooManySigners { signers } => write!(
                formatter,
                "the transaction would need {signers} signers, more than {MOST_TRANSACTION_SIGNERS}: mark fewer accounts as signers"
            ),
            Self::ComputeUnitLimitTooHigh { limit } => write_limit_too_high(formatter, *limit),
            Self::RuntimeAccount { pubkey } => write_runtime_account(formatter, pubkey),
            Self::SetAccount { pubkey, reason } => write!(
                formatter,
                "LiteSVM refused the state of account {pubkey}: {reason}"
            ),
            Self::Deploy { program, reason } => write!(
                formatter,
                "LiteSVM refused to deploy program {program}: {reason}"
            ),
            Self::NotDeployed { program } => {
                write!(
                    formatter,
                    "no program is deployed at {program}: deploy one with <key>=<program.so>"
                )
            }
            Self::NotAProgram { program, owner } => {
                write!(
                    formatter,
                    "{program} is not an ELF program: its owner is {owner}, and a trace runs only programs of the BPF loaders"
                )
            }
            Self::UnreadableProgram { program } => write!(
                formatter,
                "the program data of {program}, which holds its ELF, is missing or too short"
            ),
            Self::UnknownAccountIndex { index } => {
                write!(
                    formatter,
                    "a call the runtime recorded names account index {index}, past the transaction's keys"
                )
            }
            Self::UnloadedCode { program } => write_unloaded_code(formatter, program),
            Self::Pairing(error) => write!(formatter, "the run cannot be traced: {error}"),
            Self::Unrepresentable(error) => write!(formatter, "the run cannot be traced: {error}"),
            Self::FailedRunChangedAccount { pubkey } => {
                write!(
                    formatter,
                    "the run failed but account {pubkey} changed, which a failed instruction never does"
                )
            }
        }
    }
}

impl std::error::Error for RunError {}

fn write_runtime_account(formatter: &mut fmt::Formatter<'_>, pubkey: &Address) -> fmt::Result {
    write!(
        formatter,
        "the request sets the state of {pubkey}, a program, program data or sysvar account: deploy a program with <key>=<program.so>, and leave sysvars to the runtime"
    )
}

fn write_unloaded_code(formatter: &mut fmt::Formatter<'_>, program: &Address) -> fmt::Result {
    write!(
        formatter,
        "the program data of {program} holds another ELF than the one the runtime loaded, so a trace would name code that did not run"
    )
}

fn write_limit_too_high(formatter: &mut fmt::Formatter<'_>, limit: u64) -> fmt::Result {
    write!(
        formatter,
        "the request asks for {limit} compute units, more than the {MAX_COMPUTE_UNIT_LIMIT} a validator runs an instruction with: ask for fewer"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use runner::{ErrorValue, Event, Fields};
    use solana_instruction::Instruction;
    use solana_loader_v3_interface::state::UpgradeableLoaderState;
    use solana_message::compiled_instruction::CompiledInstruction;
    use std::str::FromStr;

    const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
    const MEMO: &str = "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr";

    /// More than Agave's log collector keeps by default: 10,000 bytes (`solana-svm-log-collector` 4.3.2).
    const LONG_MEMO_BYTES: usize = 12_000;

    fn address(text: &str) -> Address {
        Address::from_str(text).unwrap()
    }

    fn distinct_metas(count: u16) -> Vec<AccountMeta> {
        let meta = |index: u16| {
            let mut bytes = [3; 32];
            bytes[..2].copy_from_slice(&index.to_le_bytes());
            AccountMeta::new(Address::new_from_array(bytes), false)
        };
        (0..count).map(meta).collect()
    }

    fn program_data(program: Address) -> Address {
        Address::find_program_address(&[program.as_ref()], &bpf_loader_upgradeable::ID).0
    }

    fn shipped_state(pubkey: Address) -> KeyedAccount {
        KeyedAccount {
            pubkey,
            account: LiteSVM::new().get_account(&pubkey).unwrap(),
        }
    }

    fn request_with_states(program: Address, accounts: Vec<KeyedAccount>) -> Request {
        let metas = accounts
            .iter()
            .map(|keyed| AccountMeta::new_readonly(keyed.pubkey, false))
            .collect();
        let instruction = Instruction {
            program_id: program,
            accounts: metas,
            data: Vec::new(),
        };
        Request::new(instruction, ComputeUnits(200_000), accounts).unwrap()
    }

    fn request_for(program: Address, accounts: Vec<AccountMeta>) -> Request {
        let instruction = Instruction {
            program_id: program,
            accounts,
            data: Vec::new(),
        };
        Request::new(instruction, ComputeUnits(200_000), Vec::new()).unwrap()
    }

    fn recorded(program_index: u8, accounts: Vec<u8>) -> InnerInstruction {
        let instruction = CompiledInstruction {
            program_id_index: program_index,
            accounts,
            data: vec![7],
        };
        InnerInstruction {
            instruction,
            stack_height: 2,
        }
    }

    fn key(byte: u8) -> Address {
        Address::new_from_array([byte; 32])
    }

    fn state(pubkey: Address, lamports: u64) -> KeyedAccount {
        KeyedAccount {
            pubkey,
            account: Account {
                lamports,
                ..Account::default()
            },
        }
    }

    /// Verifies RQ-VER-041.
    #[test]
    fn finds_an_account_that_a_failed_run_changed() {
        let before = [state(key(1), 5), state(key(2), 5)];
        assert_eq!(first_change(&before, &before), None);
        assert_eq!(
            first_change(&before, &[state(key(1), 5), state(key(2), 4)]),
            Some(key(2))
        );
    }

    /// Verifies RQ-VER-041.
    #[test]
    fn refuses_to_trace_a_failed_run_that_changed_an_account() {
        let before = [state(key(1), 5)];
        let failure = Some(TransactionError::AccountInUse);
        let refused = outcome(failure, &before, vec![state(key(1), 6)], &[]);
        assert_eq!(
            refused,
            Err(RunError::FailedRunChangedAccount { pubkey: key(1) })
        );
        assert!(matches!(
            outcome(None, &before, vec![state(key(1), 6)], &[]),
            Ok(Outcome::Success { .. })
        ));
    }

    /// Verifies RQ-VER-018, RQ-VER-019.
    #[test]
    fn deploys_a_program_and_names_the_elf_that_ran() {
        let shipped = program::code_of(&LiteSVM::new(), address(TOKEN)).unwrap();
        let copy = Program {
            key: key(9),
            elf: shipped.elf.clone(),
        };
        let request = request_for(copy.key, Vec::new());
        let trace = LiteSvmRunner.run(&request, &[copy]).unwrap();
        assert_eq!(trace.input.elf_sha256, shipped.elf_sha256());
        assert_eq!(
            (trace.input.program, trace.input.loader),
            (key(9), bpf_loader_upgradeable::ID)
        );
    }

    /// Verifies RQ-VER-019.
    #[test]
    fn keeps_every_log_entry_however_long_the_log() {
        let memo = "a".repeat(LONG_MEMO_BYTES);
        let instruction = Instruction {
            program_id: address(MEMO),
            accounts: Vec::new(),
            data: memo.clone().into_bytes(),
        };
        let request = Request::new(instruction, ComputeUnits(200_000), Vec::new()).unwrap();
        let trace = LiteSvmRunner.run(&request, &[]).unwrap();
        assert!(matches!(trace.outcome, Outcome::Success { .. }));
        let logged = trace.events.iter().filter_map(|event| match event {
            Event::Log(log) => Some(log.text.as_str()),
            Event::Invoke(_) => None,
        });
        assert_eq!(logged.filter(|text| text.ends_with(&memo)).count(), 1);
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn runs_a_transaction_of_the_most_keys_and_traces_the_runtimes_refusal() {
        let request = request_for(address(TOKEN), distinct_metas(254));
        let trace = LiteSvmRunner.run(&request, &[]).unwrap();
        assert_eq!(trace.accounts.len(), 254);
        let refused = ErrorValue::Variant {
            name: "TooManyAccountLocks",
            fields: Fields::Unit,
        };
        assert_eq!(trace.outcome, Outcome::Failure { error: refused });
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_one_key_more_than_a_transaction_can_name() {
        let request = request_for(address(TOKEN), distinct_metas(255));
        assert_eq!(
            LiteSvmRunner.run(&request, &[]),
            Err(RunError::TooManyKeys { keys: 257 })
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_one_signer_more_than_a_transaction_can_count() {
        let signer = |meta: AccountMeta| AccountMeta {
            is_signer: true,
            ..meta
        };
        let mut metas: Vec<AccountMeta> = distinct_metas(254).into_iter().map(signer).collect();
        metas.push(AccountMeta::new_readonly(address(TOKEN), true));
        let request = request_for(address(TOKEN), metas);
        assert_eq!(
            LiteSvmRunner.run(&request, &[]),
            Err(RunError::TooManySigners { signers: 256 })
        );
    }

    /// Verifies RQ-VER-053.
    #[test]
    fn refuses_to_set_the_program_data_of_a_deployed_program() {
        let memo = program::code_of(&LiteSVM::new(), address(MEMO)).unwrap();
        let copy = Program {
            key: key(9),
            elf: memo.elf,
        };
        let token_elf = shipped_state(program_data(address(TOKEN))).account;
        let swapped = KeyedAccount {
            pubkey: program_data(copy.key),
            account: token_elf,
        };
        let request = request_with_states(copy.key, vec![swapped]);
        let refused = RunError::RuntimeAccount {
            pubkey: program_data(key(9)),
        };
        assert_eq!(LiteSvmRunner.run(&request, &[copy]), Err(refused));
    }

    /// Verifies RQ-VER-053.
    #[test]
    fn refuses_to_set_the_program_data_of_a_shipped_program() {
        let memo = program::code_of(&LiteSVM::new(), address(MEMO)).unwrap();
        let mut forged = shipped_state(program_data(address(TOKEN)));
        forged
            .account
            .data
            .truncate(UpgradeableLoaderState::size_of_programdata_metadata());
        forged.account.data.extend_from_slice(&memo.elf);
        let refused = RunError::RuntimeAccount {
            pubkey: forged.pubkey,
        };
        let request = request_with_states(address(TOKEN), vec![forged]);
        assert_eq!(LiteSvmRunner.run(&request, &[]), Err(refused));
    }

    /// Verifies RQ-VER-053.
    #[test]
    fn refuses_to_set_a_program_a_sysvar_or_an_executable_account() {
        let funded = Account {
            lamports: 1,
            ..Account::default()
        };
        let states = [
            KeyedAccount {
                pubkey: address(TOKEN),
                account: funded.clone(),
            },
            KeyedAccount {
                pubkey: sysvar::clock::ID,
                account: funded.clone(),
            },
            KeyedAccount {
                pubkey: key(8),
                account: Account {
                    owner: sysvar::ID,
                    ..funded.clone()
                },
            },
            KeyedAccount {
                pubkey: key(8),
                account: Account {
                    executable: true,
                    ..funded.clone()
                },
            },
            KeyedAccount {
                pubkey: key(8),
                account: Account {
                    owner: bpf_loader_upgradeable::ID,
                    ..funded
                },
            },
        ];
        for state in states {
            let refused = RunError::RuntimeAccount {
                pubkey: state.pubkey,
            };
            let request = request_with_states(address(MEMO), vec![state]);
            assert_eq!(LiteSvmRunner.run(&request, &[]), Err(refused));
        }
    }

    /// Verifies RQ-VER-054.
    #[test]
    fn runs_with_the_largest_compute_unit_limit_a_validator_accepts() {
        let largest = u64::from(MAX_COMPUTE_UNIT_LIMIT);
        let instruction = Instruction {
            program_id: address(MEMO),
            accounts: Vec::new(),
            data: b"cu".to_vec(),
        };
        let request = Request::new(instruction, ComputeUnits(largest), Vec::new()).unwrap();
        let trace = LiteSvmRunner.run(&request, &[]).unwrap();
        assert_eq!(trace.input.compute_unit_limit, ComputeUnits(1_400_000));
    }

    /// Verifies RQ-VER-054.
    #[test]
    fn refuses_a_compute_unit_limit_above_the_largest_a_validator_accepts() {
        for limit in [1_400_001, u64::from(u32::MAX) + 1, u64::MAX] {
            let instruction = Instruction {
                program_id: address(MEMO),
                accounts: Vec::new(),
                data: b"cu".to_vec(),
            };
            let request = Request::new(instruction, ComputeUnits(limit), Vec::new()).unwrap();
            assert_eq!(
                LiteSvmRunner.run(&request, &[]),
                Err(RunError::ComputeUnitLimitTooHigh { limit })
            );
        }
    }

    /// Verifies RQ-VER-053.
    #[test]
    fn names_the_elf_that_the_runtime_loaded() {
        let svm = LiteSVM::new();
        for shipped in [TOKEN, MEMO] {
            let code = program::code_of(&svm, address(shipped)).unwrap();
            assert_eq!(program::check_loaded(&svm, address(shipped), &code), Ok(()));
        }
    }

    /// Verifies RQ-VER-053.
    #[test]
    fn notices_program_data_written_past_the_program_cache() {
        let memo = program::code_of(&LiteSVM::new(), address(MEMO)).unwrap();
        let mut svm = LiteSVM::new();
        svm.add_program(key(9), &memo.elf).unwrap();
        let token_data = svm.get_account(&program_data(address(TOKEN))).unwrap();
        let memo_data = svm.get_account(&program_data(key(9))).unwrap();
        svm.set_account(program_data(key(9)), token_data).unwrap();
        svm.set_account(program_data(address(TOKEN)), memo_data)
            .unwrap();
        for program in [key(9), address(TOKEN)] {
            let code = program::code_of(&svm, program).unwrap();
            let unloaded = RunError::UnloadedCode { program };
            assert_eq!(program::check_loaded(&svm, program, &code), Err(unloaded));
        }
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_a_request_that_names_the_fee_payer() {
        let request = request_for(system_program::ID, vec![AccountMeta::new(FEE_PAYER, true)]);
        assert_eq!(
            LiteSvmRunner.run(&request, &[]),
            Err(RunError::FeePayerNamed)
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_to_run_a_program_that_is_not_deployed() {
        let request = request_for(key(9), Vec::new());
        assert_eq!(
            LiteSvmRunner.run(&request, &[]),
            Err(RunError::NotDeployed { program: key(9) })
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_to_run_a_built_in_program() {
        let request = request_for(system_program::ID, Vec::new());
        let refused = RunError::NotAProgram {
            program: system_program::ID,
            owner: native_loader::ID,
        };
        assert_eq!(LiteSvmRunner.run(&request, &[]), Err(refused));
    }

    /// Verifies RQ-VER-019.
    #[test]
    fn turns_a_recorded_call_into_the_request_it_made() {
        let keys = [key(1), key(2)];
        let expected = Invoke {
            depth: Depth(2),
            program: key(2),
            accounts: vec![key(1), key(1)],
            data: vec![7],
        };
        assert_eq!(call(&recorded(1, vec![0, 0]), &keys), Ok(expected));
    }

    /// Verifies RQ-VER-040.
    #[test]
    fn refuses_a_recorded_call_that_names_an_unknown_account() {
        let keys = [key(1), key(2)];
        assert_eq!(
            call(&recorded(2, vec![0]), &keys),
            Err(RunError::UnknownAccountIndex { index: 2 })
        );
        assert_eq!(
            call(&recorded(1, vec![0, 5]), &keys),
            Err(RunError::UnknownAccountIndex { index: 5 })
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn pays_fees_from_the_key_that_the_readme_names() {
        let readme = include_str!("../../README.md");
        assert!(readme.contains(&format!("`{FEE_PAYER}`")));
        assert_eq!(
            FEE_PAYER.to_string(),
            "JAQ5MVHbCkSYRzXunsrNuM2m1LS859PGveHfoYPAmcvZ"
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn lists_each_account_once_in_the_order_it_first_appears() {
        let metas =
            [key(3), key(1), key(3), key(2), key(1)].map(|pubkey| AccountMeta::new(pubkey, false));
        assert_eq!(distinct_keys(&metas), vec![key(3), key(1), key(2)]);
    }
}
