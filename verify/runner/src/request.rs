//! What a run is given: one instruction, its compute unit limit, and the states of the accounts it names.

use crate::trace::{ComputeUnits, KeyedAccount};
use solana_account::Account;
use solana_address::Address;
use solana_instruction::Instruction;
use std::collections::BTreeSet;
use std::fmt;

/// A checked request for one run.
///
/// Each account state belongs to an account that the instruction names, at most one state per
/// account, and every state is one that the runtime can hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    instruction: Instruction,
    compute_unit_limit: ComputeUnits,
    accounts: Vec<KeyedAccount>,
}

/// A program to deploy before a run: its key and its ELF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// The key the program is deployed at.
    pub key: Address,
    /// The ELF file's bytes.
    pub elf: Vec<u8>,
}

/// Why a request was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    /// A state is given for an account that the instruction does not name.
    UnlistedAccount {
        /// The account.
        pubkey: Address,
    },
    /// Two states are given for one account.
    RepeatedAccount {
        /// The account.
        pubkey: Address,
    },
    /// A state has no lamports but is not empty, so the runtime could not hold it.
    EmptyAccountWithState {
        /// The account.
        pubkey: Address,
    },
}

impl Request {
    /// Checks the parts of a request. An account the instruction names without a state keeps
    /// whatever the runtime holds for it.
    ///
    /// # Errors
    /// [`RequestError`] for a state of an account the instruction does not name, a second state of
    /// one account, or a state with no lamports and any other field that is not empty.
    pub fn new(
        instruction: Instruction,
        compute_unit_limit: ComputeUnits,
        accounts: Vec<KeyedAccount>,
    ) -> Result<Self, RequestError> {
        let named: BTreeSet<Address> = instruction
            .accounts
            .iter()
            .map(|meta| meta.pubkey)
            .collect();
        let mut given = BTreeSet::new();
        for keyed in &accounts {
            let pubkey = keyed.pubkey;
            if !named.contains(&pubkey) {
                return Err(RequestError::UnlistedAccount { pubkey });
            }
            if !given.insert(pubkey) {
                return Err(RequestError::RepeatedAccount { pubkey });
            }
            if keyed.account.lamports == 0 && keyed.account != Account::default() {
                return Err(RequestError::EmptyAccountWithState { pubkey });
            }
        }
        Ok(Self {
            instruction,
            compute_unit_limit,
            accounts,
        })
    }

    /// The instruction to run.
    #[must_use]
    pub fn instruction(&self) -> &Instruction {
        &self.instruction
    }

    /// The most compute units the run may use.
    #[must_use]
    pub fn compute_unit_limit(&self) -> ComputeUnits {
        self.compute_unit_limit
    }

    /// The account states to set before the run, in the order given.
    #[must_use]
    pub fn accounts(&self) -> &[KeyedAccount] {
        &self.accounts
    }
}

impl fmt::Display for RequestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnlistedAccount { pubkey } => write!(
                formatter,
                "account {pubkey} has a state but is not in the instruction's account list: \
                 add it to the list or drop its state"
            ),
            Self::RepeatedAccount { pubkey } => {
                write!(
                    formatter,
                    "account {pubkey} has two states: give each account one"
                )
            }
            Self::EmptyAccountWithState { pubkey } => write!(
                formatter,
                "account {pubkey} has 0 lamports, so the runtime would not hold it, but its owner, \
                 data, executable flag or rent epoch is set: give it lamports, or leave those empty"
            ),
        }
    }
}

impl std::error::Error for RequestError {}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_instruction::AccountMeta;

    fn key(byte: u8) -> Address {
        Address::new_from_array([byte; 32])
    }

    fn instruction(accounts: &[Address]) -> Instruction {
        let metas = accounts
            .iter()
            .map(|pubkey| AccountMeta::new(*pubkey, false))
            .collect();
        Instruction {
            program_id: key(9),
            accounts: metas,
            data: Vec::new(),
        }
    }

    fn state(pubkey: Address, account: Account) -> KeyedAccount {
        KeyedAccount { pubkey, account }
    }

    fn funded() -> Account {
        Account {
            lamports: 1,
            ..Account::default()
        }
    }

    fn request(names: &[Address], accounts: Vec<KeyedAccount>) -> Result<Request, RequestError> {
        Request::new(instruction(names), ComputeUnits(200_000), accounts)
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn accepts_states_for_some_of_the_named_accounts() {
        let accepted = request(&[key(1), key(2), key(1)], vec![state(key(1), funded())]).unwrap();
        assert_eq!(accepted.accounts(), &[state(key(1), funded())]);
        assert_eq!(accepted.instruction().accounts.len(), 3);
        assert_eq!(accepted.compute_unit_limit(), ComputeUnits(200_000));
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn accepts_an_instruction_with_no_accounts_and_no_data() {
        let accepted = request(&[], Vec::new()).unwrap();
        assert!(
            accepted.instruction().accounts.is_empty() && accepted.instruction().data.is_empty()
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_a_state_for_an_account_the_instruction_does_not_name() {
        let refused = request(&[key(1)], vec![state(key(2), funded())]);
        assert_eq!(
            refused,
            Err(RequestError::UnlistedAccount { pubkey: key(2) })
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_two_states_for_one_account() {
        let refused = request(
            &[key(1)],
            vec![state(key(1), funded()), state(key(1), funded())],
        );
        assert_eq!(
            refused,
            Err(RequestError::RepeatedAccount { pubkey: key(1) })
        );
    }

    /// Verifies RQ-VER-042.
    #[test]
    fn accepts_an_empty_account_with_no_lamports() {
        assert!(request(&[key(1)], vec![state(key(1), Account::default())]).is_ok());
    }

    /// Verifies RQ-VER-042.
    #[test]
    fn refuses_an_account_with_no_lamports_and_anything_else_set() {
        let with_data = Account {
            data: vec![0],
            ..Account::default()
        };
        let with_owner = Account {
            owner: key(7),
            ..Account::default()
        };
        let executable = Account {
            executable: true,
            ..Account::default()
        };
        let with_rent_epoch = Account {
            rent_epoch: 1,
            ..Account::default()
        };
        for account in [with_data, with_owner, executable, with_rent_epoch] {
            let refused = request(&[key(1)], vec![state(key(1), account)]);
            assert_eq!(
                refused,
                Err(RequestError::EmptyAccountWithState { pubkey: key(1) })
            );
        }
    }

    /// Verifies RQ-VER-042.
    #[test]
    fn says_what_to_do_about_an_account_the_runtime_could_not_hold() {
        let message = RequestError::EmptyAccountWithState { pubkey: key(0) }.to_string();
        assert_eq!(
            message,
            "account 11111111111111111111111111111111 has 0 lamports, so the runtime would not hold \
             it, but its owner, data, executable flag or rent epoch is set: give it lamports, or \
             leave those empty"
        );
    }
}
