//! Lays out a case's input as Agave v4.5.0 does, so that a case's expected layout can be checked
//! against the source it is said to follow. Mirrors `program-runtime/src/serialization.rs` at
//! `889c59a6add6f8f9ee10aa604d8efd93cd788353`, for cases with account data in regions of its own.

use crate::case::{AccountAddresses, Case, Expected, Feature, Layout, Region};
use crate::xxh64::xxh64;
use solana_sdk_ids::{bpf_loader_deprecated, bpf_loader_upgradeable};

/// Where the VM's input region starts: `MM_INPUT_START` of `solana-sbpf` 0.27.0, `src/ebpf.rs`.
const INPUT_START: u64 = 4 << 32;
/// Address space reserved after each account's data in the aligned layout:
/// `MAX_PERMITTED_DATA_INCREASE` of `solana-account-info` 3.1.1.
const DATA_INCREASE_BYTES: u64 = 10 * 1024;
/// `BPF_ALIGN_OF_U128` of `solana-program-entrypoint` 3.1.1.
const ALIGN_BYTES: usize = 8;
/// `NON_DUP_MARKER` of `solana-program-entrypoint` 3.1.1.
const NOT_A_DUPLICATE: u8 = u8::MAX;
/// `MAX_ACCOUNTS_PER_INSTRUCTION` of Agave's `transaction-context`.
const MOST_INSTRUCTION_ACCOUNTS: usize = 255;
/// The rent epoch that every serialized account carries.
const RENT_EPOCH: u64 = u64::MAX;

/// The two rules that decide the flags an account is serialized with, which live outside
/// `serialization.rs`. Each can be left out, to show which cases depend on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    /// A repeated account takes the OR of its occurrences' flags (Agave
    /// `transaction-context/src/transaction.rs`, `deduplicate_accounts`).
    pub or_repeated_flags: bool,
    /// The invoked program's own account is read-only unless the upgradeable loader is among the
    /// accounts (`solana-message` 6.0.0, `is_program_id_write_demoted`).
    pub demote_program: bool,
}

impl Rules {
    /// Both rules, as a validator applies them.
    pub const VALIDATOR: Self = Self {
        or_repeated_flags: true,
        demote_program: true,
    };
}

/// Why a case was not laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRebuilt {
    /// The case expects serialization to fail, so there is no layout to compare.
    ExpectsFailure,
    /// The case turns off `virtual_address_space_adjustments` or `account_data_direct_mapping`;
    /// the rebuild covers only cases with both on, as every vector at the pin is.
    OtherAddressSpace,
    /// No account holds the program, so Agave reports an error.
    NoProgramAccount,
    /// More than 255 instruction accounts, which Agave refuses.
    TooManyAccounts,
}

/// Whether the layout a case expects is the one Agave's source gives under `rules`.
///
/// # Errors
/// When the case is one the rebuild does not cover; [`NotRebuilt`] says why.
pub fn agrees(case: &Case, rules: Rules) -> Result<bool, NotRebuilt> {
    let Expected::Serialized(expected) = case.expected() else {
        return Err(NotRebuilt::ExpectsFailure);
    };
    Ok(&layout(case, rules)? == expected)
}

/// The layout Agave's source gives a case under `rules`.
///
/// # Errors
/// When the case is one the rebuild does not cover; [`NotRebuilt`] says why.
pub fn layout(case: &Case, rules: Rules) -> Result<Layout, NotRebuilt> {
    if !case.enables(Feature::VirtualAddressSpaceAdjustments)
        || !case.enables(Feature::AccountDataDirectMapping)
    {
        return Err(NotRebuilt::OtherAddressSpace);
    }
    if case.instruction_accounts().len() > MOST_INSTRUCTION_ACCOUNTS {
        return Err(NotRebuilt::TooManyAccounts);
    }
    let program = case.program_account().ok_or(NotRebuilt::NoProgramAccount)?;
    let aligned = program.owner != bpf_loader_deprecated::ID;
    let flags = serialized_flags(case, rules);
    let mut buffer = Buffer::new(aligned);
    let mut account_addresses: Vec<AccountAddresses> = Vec::new();
    let mut account_starts = Vec::new();
    buffer.write(&length(case.instruction_accounts().len()).to_le_bytes());
    for (position, flags) in flags.iter().enumerate() {
        let first = first_occurrence(case, position);
        if first == position {
            account_starts.push(buffer.address());
            let entry = AccountEntry {
                case,
                position,
                flags: *flags,
            };
            account_addresses.push(buffer.write_account(&entry));
        } else {
            account_starts.push(account_starts[first]);
            account_addresses.push(account_addresses[first]);
            buffer.write_duplicate(first);
        }
    }
    buffer.write(&length(case.instruction_data().len()).to_le_bytes());
    buffer.write(case.instruction_data());
    buffer.write(case.program_id().as_ref());
    if aligned && case.enables(Feature::DirectAccountPointersInProgramInput) {
        buffer.write(&vec![0; padding(buffer.bytes.len())]);
        for start in account_starts {
            buffer.write(&start.to_le_bytes());
        }
    }
    let (bytes, regions) = buffer.finish();
    Ok(Layout {
        buffer_xxh64: xxh64(&bytes),
        regions,
        account_addresses,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Flags {
    is_signer: bool,
    is_writable: bool,
}

struct AccountEntry<'a> {
    case: &'a Case,
    position: usize,
    flags: Flags,
}

fn serialized_flags(case: &Case, rules: Rules) -> Vec<Flags> {
    let accounts = case.instruction_accounts();
    let upgradeable_loader_present = case.program_id() == bpf_loader_upgradeable::ID
        || accounts
            .iter()
            .any(|account| case.account_of(account).address == bpf_loader_upgradeable::ID);
    accounts
        .iter()
        .map(|account| {
            let occurrences = accounts.iter().filter(|other| {
                rules.or_repeated_flags && other.account_index() == account.account_index()
            });
            let mut flags = Flags {
                is_signer: account.is_signer,
                is_writable: account.is_writable,
            };
            for other in occurrences {
                flags.is_signer |= other.is_signer;
                flags.is_writable |= other.is_writable;
            }
            let is_program = case.account_of(account).address == case.program_id();
            if rules.demote_program && is_program && !upgradeable_loader_present {
                flags.is_writable = false;
            }
            flags
        })
        .collect()
}

fn first_occurrence(case: &Case, position: usize) -> usize {
    let accounts = case.instruction_accounts();
    let index = accounts[position].account_index();
    accounts
        .iter()
        .position(|account| account.account_index() == index)
        .unwrap_or(position)
}

/// The serialized buffer and the regions it is cut into: Agave's `Serializer`, lines 78 to 237.
struct Buffer {
    bytes: Vec<u8>,
    regions: Vec<Region>,
    vm_address: u64,
    region_start: usize,
    aligned: bool,
}

impl Buffer {
    fn new(aligned: bool) -> Self {
        Self {
            bytes: Vec::new(),
            regions: Vec::new(),
            vm_address: INPUT_START,
            region_start: 0,
            aligned,
        }
    }

    fn address(&self) -> u64 {
        self.vm_address + length(self.bytes.len() - self.region_start)
    }

    fn write(&mut self, bytes: &[u8]) -> u64 {
        let address = self.address();
        self.bytes.extend_from_slice(bytes);
        address
    }

    fn push_region(&mut self) {
        let size_bytes = length(self.bytes.len() - self.region_start);
        self.regions.push(Region {
            vm_address: self.vm_address,
            size_bytes,
            is_writable: true,
        });
        self.region_start = self.bytes.len();
        self.vm_address += size_bytes;
    }

    fn write_duplicate(&mut self, first: usize) {
        self.write(&[u8::try_from(first).unwrap_or(u8::MAX)]);
        if self.aligned {
            self.write(&[0; 7]);
        }
    }

    fn write_account(&mut self, account: &AccountEntry<'_>) -> AccountAddresses {
        let instruction_account = &account.case.instruction_accounts()[account.position];
        let state = account.case.account_of(instruction_account);
        let flags = [
            u8::from(account.flags.is_signer),
            u8::from(account.flags.is_writable),
        ];
        let data_bytes = length(state.data.len());
        self.write(&[NOT_A_DUPLICATE]);
        self.write(&flags);
        let mut addresses = AccountAddresses {
            original_data_bytes: data_bytes,
            ..AccountAddresses::default()
        };
        if self.aligned {
            self.write(&[u8::from(state.executable), 0, 0, 0, 0]);
            addresses.key = self.write(state.address.as_ref());
            addresses.owner = self.write(state.owner.as_ref());
            addresses.lamports = self.write(&state.lamports.to_le_bytes());
            self.write(&data_bytes.to_le_bytes());
            let can_change = account.flags.is_writable && state.owner == account.case.program_id();
            addresses.data = self.map_data(state.data.len(), can_change);
        } else {
            addresses.key = self.write(state.address.as_ref());
            addresses.lamports = self.write(&state.lamports.to_le_bytes());
            self.write(&data_bytes.to_le_bytes());
            let can_change = account.flags.is_writable && state.owner == account.case.program_id();
            addresses.data = self.map_data(state.data.len(), can_change);
            addresses.owner = self.write(state.owner.as_ref());
            self.write(&[u8::from(state.executable)]);
        }
        self.write(&RENT_EPOCH.to_le_bytes());
        addresses
    }

    /// Agave's `write_account` with both address-space features on, lines 160 to 207.
    fn map_data(&mut self, data_bytes: usize, can_change: bool) -> u64 {
        self.push_region();
        let data_address = self.vm_address;
        let increase = if self.aligned { DATA_INCREASE_BYTES } else { 0 };
        let reserved = length(data_bytes) + increase;
        if reserved > 0 {
            let region = Region {
                vm_address: data_address,
                size_bytes: length(data_bytes),
                is_writable: can_change,
            };
            self.regions.push(region);
            self.vm_address += reserved;
        }
        if self.aligned {
            self.bytes.extend_from_slice(&[0; ALIGN_BYTES]);
            self.region_start += ALIGN_BYTES - padding(data_bytes);
        }
        data_address
    }

    fn finish(mut self) -> (Vec<u8>, Vec<Region>) {
        self.push_region();
        (self.bytes, self.regions)
    }
}

/// Bytes from `offset` up to the next multiple of 8.
fn padding(offset: usize) -> usize {
    (ALIGN_BYTES - offset % ALIGN_BYTES) % ALIGN_BYTES
}

fn length(bytes: usize) -> u64 {
    u64::try_from(bytes).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::case::Account;
    use crate::fixtures::{account, case, key};
    use solana_sdk_ids::bpf_loader;

    const BASE: u64 = 4 << 32;

    fn region(offset: u64, size_bytes: u64, is_writable: bool) -> Region {
        Region {
            vm_address: BASE + offset,
            size_bytes,
            is_writable,
        }
    }

    fn addresses(data_bytes: u64, [data, key, lamports, owner]: [u64; 4]) -> AccountAddresses {
        AccountAddresses {
            original_data_bytes: data_bytes,
            data: BASE + data,
            key: BASE + key,
            lamports: BASE + lamports,
            owner: BASE + owner,
        }
    }

    fn without_pointers(mut case: Case) -> Case {
        case.feature_prefixes
            .retain(|prefix| *prefix != Feature::DirectAccountPointersInProgramInput.prefix());
        case
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn lays_out_the_first_hand_checked_vector() {
        let accounts = vec![account(1, bpf_loader::ID, 30), account(2, key(3), 5)];
        let layout = layout(
            &without_pointers(case(accounts, &[(1, false, false)], 36)),
            Rules::VALIDATOR,
        )
        .unwrap();
        assert_eq!(
            layout.regions,
            vec![
                region(0, 96, true),
                region(96, 5, false),
                region(10_341, 87, true)
            ]
        );
        assert_eq!(
            layout.account_addresses,
            vec![addresses(5, [96, 16, 80, 48])]
        );
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn lays_out_the_second_hand_checked_vector_in_the_old_layout() {
        let accounts = vec![
            account(1, bpf_loader_deprecated::ID, 30),
            account(2, key(3), 129),
        ];
        let layout = layout(
            &without_pointers(case(accounts, &[(1, false, false)], 582)),
            Rules::VALIDATOR,
        )
        .unwrap();
        assert_eq!(
            layout.regions,
            vec![
                region(0, 59, true),
                region(59, 129, false),
                region(188, 663, true)
            ]
        );
        assert_eq!(
            layout.account_addresses,
            vec![addresses(129, [59, 11, 43, 188])]
        );
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn lays_out_the_third_hand_checked_vector_with_account_pointers() {
        let accounts = vec![
            account(1, bpf_loader_upgradeable::ID, 36),
            account(5, key(3), 7),
            account(2, key(3), 39),
        ];
        let layout = layout(
            &case(accounts, &[(2, true, false), (0, false, false)], 110),
            Rules::VALIDATOR,
        )
        .unwrap();
        let expected = vec![
            region(0, 96, true),
            region(96, 39, false),
            region(10_375, 97, true),
            region(10_472, 36, false),
            region(20_748, 180, true),
        ];
        assert_eq!(layout.regions, expected);
        let first = addresses(39, [96, 16, 80, 48]);
        assert_eq!(
            layout.account_addresses,
            vec![first, addresses(36, [10_472, 10_392, 10_456, 10_424])]
        );
    }

    /// Verifies RQ-VER-025, RQ-PLAT-018.
    #[test]
    fn ors_the_flags_of_a_repeated_account_and_demotes_the_program() {
        let accounts = vec![account(1, bpf_loader::ID, 0), account(2, key(1), 0)];
        let case = case(
            accounts,
            &[(1, false, false), (1, true, true), (0, false, true)],
            0,
        );
        let flags = |rules| serialized_flags(&case, rules);
        let both = flags(Rules::VALIDATOR);
        assert_eq!(
            (both[0].is_signer, both[0].is_writable, both[2].is_writable),
            (true, true, false)
        );
        let without_or = flags(Rules {
            or_repeated_flags: false,
            demote_program: true,
        });
        assert_eq!(
            (without_or[0].is_signer, without_or[0].is_writable),
            (false, false)
        );
        assert!(
            flags(Rules {
                or_repeated_flags: true,
                demote_program: false
            })[2]
                .is_writable
        );
        let layout = layout(&case, Rules::VALIDATOR).unwrap();
        assert!(
            layout.regions[1].is_writable,
            "a writable account owned by the program may change"
        );
    }

    /// Verifies RQ-VER-025, RQ-PLAT-018.
    #[test]
    fn keeps_the_program_writable_when_the_upgradeable_loader_is_present() {
        let accounts = vec![
            account(1, bpf_loader::ID, 0),
            Account {
                address: bpf_loader_upgradeable::ID,
                ..account(4, key(9), 0)
            },
        ];
        let case = case(accounts, &[(0, false, true), (1, false, false)], 0);
        assert!(serialized_flags(&case, Rules::VALIDATOR)[0].is_writable);
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn says_which_cases_it_does_not_lay_out() {
        let accounts = vec![account(1, bpf_loader::ID, 0)];
        let failing = case(accounts.clone(), &[(0, false, false)], 0);
        assert_eq!(
            agrees(&failing, Rules::VALIDATOR),
            Err(NotRebuilt::ExpectsFailure)
        );
        let mut other_space = failing.clone();
        other_space.feature_prefixes.clear();
        assert_eq!(
            layout(&other_space, Rules::VALIDATOR),
            Err(NotRebuilt::OtherAddressSpace)
        );
        let no_program = case(vec![account(2, key(3), 0)], &[(0, false, false)], 0);
        assert_eq!(
            layout(&no_program, Rules::VALIDATOR),
            Err(NotRebuilt::NoProgramAccount)
        );
        let too_many = case(accounts, &[(0, false, false); 256], 0);
        assert_eq!(
            layout(&too_many, Rules::VALIDATOR),
            Err(NotRebuilt::TooManyAccounts)
        );
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn agrees_only_with_the_layout_it_rebuilds() {
        let accounts = vec![account(1, bpf_loader::ID, 30), account(2, key(3), 5)];
        let mut case = case(accounts, &[(1, false, false)], 36);
        let rebuilt = layout(&case, Rules::VALIDATOR).unwrap();
        case.expected = Expected::Serialized(rebuilt.clone());
        assert_eq!(agrees(&case, Rules::VALIDATOR), Ok(true));
        case.expected = Expected::Serialized(Layout {
            buffer_xxh64: rebuilt.buffer_xxh64 ^ 1,
            ..rebuilt
        });
        assert_eq!(agrees(&case, Rules::VALIDATOR), Ok(false));
    }
}
