//! A serialization case: the instruction whose input a validator serialized, and what it produced.

use solana_address::Address;

/// One serialization case, read from a vector. Every instruction account names an account of the
/// case, so [`Case::account_of`] never fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub(crate) program_id: Address,
    pub(crate) accounts: Vec<Account>,
    pub(crate) instruction_accounts: Vec<InstructionAccount>,
    pub(crate) instruction_data: Vec<u8>,
    pub(crate) compute_units: u64,
    pub(crate) feature_prefixes: Vec<u64>,
    pub(crate) expected: Expected,
}

impl Case {
    /// The program that the instruction invokes.
    #[must_use]
    pub fn program_id(&self) -> Address {
        self.program_id
    }

    /// The transaction's accounts that the case gives, in the vector's order.
    #[must_use]
    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    /// The instruction's accounts, in order, each naming one of [`Case::accounts`].
    #[must_use]
    pub fn instruction_accounts(&self) -> &[InstructionAccount] {
        &self.instruction_accounts
    }

    /// The account that an instruction account names.
    #[must_use]
    pub fn account_of(&self, instruction_account: &InstructionAccount) -> &Account {
        &self.accounts[instruction_account.account]
    }

    /// The instruction data.
    #[must_use]
    pub fn instruction_data(&self) -> &[u8] {
        &self.instruction_data
    }

    /// The compute units available to the instruction.
    #[must_use]
    pub fn compute_units(&self) -> u64 {
        self.compute_units
    }

    /// Whether the case turns `feature` on.
    #[must_use]
    pub fn enables(&self, feature: Feature) -> bool {
        self.feature_prefixes.contains(&feature.prefix())
    }

    /// The first account whose address is the program's, which holds the program.
    #[must_use]
    pub fn program_account(&self) -> Option<&Account> {
        self.accounts
            .iter()
            .find(|account| account.address == self.program_id)
    }

    /// What the validator produced.
    #[must_use]
    pub fn expected(&self) -> &Expected {
        &self.expected
    }
}

/// An account as the case gives it, before serialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// The account's address.
    pub address: Address,
    /// Its balance.
    pub lamports: u64,
    /// Whether it holds a program.
    pub executable: bool,
    /// The program that owns it.
    pub owner: Address,
    /// Its data.
    pub data: Vec<u8>,
}

/// One account of the instruction, with the flags the instruction gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstructionAccount {
    pub(crate) account: usize,
    /// Whether the instruction marks it as a signer.
    pub is_signer: bool,
    /// Whether the instruction marks it as writable.
    pub is_writable: bool,
}

impl InstructionAccount {
    /// Where in [`Case::accounts`] its account is.
    #[must_use]
    pub fn account_index(&self) -> usize {
        self.account
    }
}

/// What the validator produced for a case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expected {
    /// Serialization failed.
    Fails,
    /// Serialization succeeded with this layout.
    Serialized(Layout),
}

/// The program's input as a validator laid it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// The XXH64, seed 0, of the serialized buffer, which holds no account data when account data
    /// is mapped directly.
    pub buffer_xxh64: u64,
    /// The input regions, in order.
    pub regions: Vec<Region>,
    /// For each instruction account, in order, where its fields are.
    pub account_addresses: Vec<AccountAddresses>,
}

/// One region of the VM's input memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    /// The VM address where it starts.
    pub vm_address: u64,
    /// Its length.
    pub size_bytes: u64,
    /// Whether the program may write to it.
    pub is_writable: bool,
}

/// Where the fields of one serialized account are, as VM addresses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccountAddresses {
    /// The account's data length when it was serialized.
    pub original_data_bytes: u64,
    /// Its data.
    pub data: u64,
    /// Its address.
    pub key: u64,
    /// Its lamports.
    pub lamports: u64,
    /// Its owner.
    pub owner: u64,
}

/// The features that change how a validator serializes a program's input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Feature {
    /// SIMD-0460: account data gets regions of its own in the input.
    VirtualAddressSpaceAdjustments,
    /// Account data is mapped in place, not copied into the buffer.
    AccountDataDirectMapping,
    /// SIMD-0449: the input ends with an array of pointers to the accounts.
    DirectAccountPointersInProgramInput,
}

impl Feature {
    /// Every feature, in the order they print.
    pub const ALL: [Self; 3] = [
        Self::VirtualAddressSpaceAdjustments,
        Self::AccountDataDirectMapping,
        Self::DirectAccountPointersInProgramInput,
    ];

    /// The feature's name in Agave's feature set.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::VirtualAddressSpaceAdjustments => "virtual_address_space_adjustments",
            Self::AccountDataDirectMapping => "account_data_direct_mapping",
            Self::DirectAccountPointersInProgramInput => "direct_account_pointers_in_program_input",
        }
    }

    /// How a vector names the feature: the first 8 bytes of its ID, read as a little-endian integer
    /// (protosol `context.proto`, message `FeatureSet`). The IDs are Agave v4.5.0's, from
    /// `feature-set/src/lib.rs`.
    #[must_use]
    pub fn prefix(self) -> u64 {
        let id = match self {
            Self::VirtualAddressSpaceAdjustments => "7VgiehxNxu53KdxgLspGQY8myE6f7UokaWa4jsGcaSz",
            Self::AccountDataDirectMapping => "CR3dVN2Yoo95Y96kLSTaziWDAQT2MNEpiWh5cqVq2pNE",
            Self::DirectAccountPointersInProgramInput => {
                "ptr9umikaeAS7ZBBp2fsfRhie16F1V2jCKA2y6gXNAK"
            }
        };
        let bytes = Address::from_str_const(id).to_bytes();
        u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{account, case, key};

    /// Verifies RQ-VER-025.
    #[test]
    fn finds_the_program_account_and_each_instruction_accounts_account() {
        let accounts = vec![
            account(2, key(1), 0),
            account(1, key(9), 3),
            account(1, key(8), 0),
        ];
        let case = case(accounts, &[(2, true, false), (0, false, true)], 0);
        assert_eq!(
            case.program_account().map(|account| account.owner),
            Some(key(9))
        );
        let [first, second] = [
            case.instruction_accounts()[0],
            case.instruction_accounts()[1],
        ];
        assert_eq!(
            (first.account_index(), case.account_of(&first).owner),
            (2, key(8))
        );
        assert_eq!(case.account_of(&second).address, key(2));
        let mut without_program = case.clone();
        without_program
            .accounts
            .retain(|account| account.address != key(1));
        assert_eq!(without_program.program_account(), None);
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn names_features_as_the_vectors_do() {
        assert_eq!(
            Feature::VirtualAddressSpaceAdjustments.prefix(),
            14_857_268_639_314_979_073
        );
        assert_eq!(
            Feature::AccountDataDirectMapping.prefix(),
            3_847_089_712_262_519_209
        );
        assert_eq!(
            Feature::DirectAccountPointersInProgramInput.prefix(),
            4_838_591_498_929_587_212
        );
    }
}
