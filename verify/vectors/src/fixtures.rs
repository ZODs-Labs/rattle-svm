//! Cases built by hand for the unit tests: the program is `key(1)`, every serialization feature
//! is on, and serialization is expected to fail until a test says otherwise.

use crate::case::{Account, Case, Expected, Feature, InstructionAccount};
use solana_address::Address;

pub(crate) fn key(seed: u8) -> Address {
    Address::new_from_array([seed; 32])
}

pub(crate) fn account(seed: u8, owner: Address, data_bytes: usize) -> Account {
    Account {
        address: key(seed),
        lamports: 7,
        executable: false,
        owner,
        data: vec![seed; data_bytes],
    }
}

/// A case of `accounts`, with instruction accounts given as (account, is signer, is writable).
pub(crate) fn case(
    accounts: Vec<Account>,
    instruction_accounts: &[(usize, bool, bool)],
    data_bytes: usize,
) -> Case {
    Case {
        program_id: key(1),
        accounts,
        instruction_accounts: instruction_accounts
            .iter()
            .map(|&(account, is_signer, is_writable)| InstructionAccount {
                account,
                is_signer,
                is_writable,
            })
            .collect(),
        instruction_data: vec![0; data_bytes],
        compute_units: 0,
        feature_prefixes: Feature::ALL.map(Feature::prefix).to_vec(),
        expected: Expected::Fails,
    }
}
