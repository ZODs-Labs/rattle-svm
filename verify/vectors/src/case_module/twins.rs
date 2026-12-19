//! The twins of a serialized case (seam S7, `docs/seams/cases.md`): copies with one edit that a
//! comparator of the harness must refuse, each written where its condition holds.

use super::claim;
use super::text::{
    addresses_record, data_region_names, multi_line_records, names, numbers, one_line_records,
    region_record, region_text,
};
use crate::case::{Account, Case, Layout};

/// 2^64: one more than any balance that a `u64` holds.
const PAST_U64: u128 = 1 << 64;
/// One more than any byte.
const PAST_BYTE: u16 = 256;
/// The comparator of every loader twin.
const LOADER: &str = "may_give_input";
/// The one twin that a case imports `drop` for.
pub(super) const DATA_TWIN: &str = "twin_data_off_by_one";

/// A twin of a case: its name, the record update of `case` that makes it, and the comparator that
/// must refuse it.
pub(super) struct Twin {
    pub(super) name: &'static str,
    edit: String,
    comparator: &'static str,
}

impl Twin {
    pub(super) fn declarations(&self) -> [String; 2] {
        [
            format!(
                "abbrev pub {0} : Case\n{0} = record case{1}",
                self.name, self.edit
            ),
            claim(
                &format!("{}_refused", self.name),
                self.comparator,
                self.name,
                false,
            ),
        ]
    }
}

/// The twins of a serialized case, in the order of the seam's tables, each where its condition holds.
pub(super) fn twins(case: &Case, layout: &Layout) -> Vec<Twin> {
    let mut twins = vec![index_past_accounts(case)];
    if let Some(first) = case.accounts().first() {
        twins.extend(first_account_twins(first, case.accounts().len()));
    }
    twins.push(Twin {
        name: "twin_instruction_byte_past_255",
        edit: format!(" {{ instruction_data = {PAST_BYTE} ∷ case.instruction_data }}"),
        comparator: LOADER,
    });
    twins.push(Twin {
        name: "twin_program_not_an_account",
        edit: format!(
            " {{\n    program_id = {} }}",
            numbers(&least_key_of_no_account(case.accounts()), 8)
        ),
        comparator: LOADER,
    });
    twins.push(Twin {
        name: "twin_hash_off_by_one",
        edit: format!(
            " {{\n    expected = serialized (record layout {{ buffer_xxh64 = {} }}) }}",
            layout.buffer_xxh64.wrapping_add(1)
        ),
        comparator: "gives_recorded_hash",
    });
    twins.extend(region_off_by_one(layout));
    twins.extend(address_off_by_one(layout));
    twins.extend(data_off_by_one(case));
    twins
}

fn index_past_accounts(case: &Case) -> Twin {
    Twin {
        name: "twin_index_past_accounts",
        edit: format!(
            " {{\n    instruction_accounts =\n      record {{ account_index = {}; is_signer = false; \
             is_writable = false }} ∷ case.instruction_accounts }}",
            case.accounts().len()
        ),
        comparator: LOADER,
    }
}

/// The three twins that replace the first account, `account_0`, and name the others.
fn first_account_twins(first: &Account, accounts: usize) -> [Twin; 3] {
    let others: Vec<String> = (1..accounts).map(|j| format!("account_{j}")).collect();
    let owner = first.owner.to_bytes();
    let in_place = |replaced: &str| names(&[&[replaced.to_owned()], others.as_slice()].concat());
    let others_below = others
        .iter()
        .map(|name| format!(",\n      {name}"))
        .collect::<Vec<_>>()
        .concat();
    [
        Twin {
            name: "twin_owner_of_31_bytes",
            edit: format!(
                " {{\n    accounts = [\n      record account_0 {{\n        owner = {} }}{others_below} ] }}",
                numbers(&owner[..owner.len() - 1], 12)
            ),
            comparator: LOADER,
        },
        Twin {
            name: "twin_lamports_past_u64",
            edit: format!(
                " {{\n    accounts = {} }}",
                in_place(&format!("record account_0 {{ lamports = {PAST_U64} }}"))
            ),
            comparator: LOADER,
        },
        Twin {
            name: "twin_data_byte_past_255",
            edit: format!(
                " {{\n    accounts = {} }}",
                in_place(&format!(
                    "record account_0 {{ data_bytes = {PAST_BYTE} ∷ account_data_0 }}"
                ))
            ),
            comparator: LOADER,
        },
    ]
}

fn region_off_by_one(layout: &Layout) -> Option<Twin> {
    let (first, rest) = layout.regions.split_first()?;
    let mut regions = vec![region_text(first, u128::from(first.size_bytes) + 1)];
    regions.extend(rest.iter().map(region_record));
    Some(Twin {
        name: "twin_region_off_by_one",
        edit: format!(
            " {{\n    expected = serialized (record layout {{\n      regions = {} }}) }}",
            one_line_records(&regions, 8)
        ),
        comparator: "gives_recorded_regions",
    })
}

fn address_off_by_one(layout: &Layout) -> Option<Twin> {
    let (first, rest) = layout.account_addresses.split_first()?;
    let mut addresses = vec![addresses_record(first, u128::from(first.key) + 1, 8)];
    addresses.extend(
        rest.iter()
            .map(|addresses| addresses_record(addresses, u128::from(addresses.key), 8)),
    );
    Some(Twin {
        name: "twin_address_off_by_one",
        edit: format!(
            " {{\n    expected = serialized (record layout {{\n      account_addresses = {} }}) }}",
            multi_line_records(&addresses)
        ),
        comparator: "gives_recorded_addresses",
    })
}

fn data_off_by_one(case: &Case) -> Option<Twin> {
    let (position, first_byte) =
        case.instruction_accounts()
            .iter()
            .enumerate()
            .find_map(|(position, entry)| {
                let first_byte = case.account_of(entry).data.first()?;
                Some((position, *first_byte))
            })?;
    let entries: Vec<String> = data_region_names(case)
        .into_iter()
        .enumerate()
        .map(|(at, name)| {
            if at == position {
                format!("{} ∷ drop 1 {name}", first_byte.wrapping_add(1))
            } else {
                name
            }
        })
        .collect();
    Some(Twin {
        name: DATA_TWIN,
        edit: format!(
            " {{\n    expected = serialized (record layout {{ data_region_bytes = {} }}) }}",
            names(&entries)
        ),
        comparator: "gives_data_region_bytes",
    })
}

/// The least key, comparing bytes from the first, that is no account's address. The first
/// `accounts.len() + 1` keys in that order cannot all be taken, so it is among them.
pub(super) fn least_key_of_no_account(accounts: &[Account]) -> [u8; 32] {
    let taken = |rank: usize| {
        accounts
            .iter()
            .any(|account| account.address.to_bytes() == key_of_rank(rank))
    };
    key_of_rank((0..=accounts.len()).take_while(|rank| taken(*rank)).count())
}

/// The key whose bytes, read as one big-endian number, are `rank`.
pub(super) fn key_of_rank(rank: usize) -> [u8; 32] {
    let mut key = [0; 32];
    let tail = rank.to_be_bytes();
    key[32 - tail.len()..].copy_from_slice(&tail);
    key
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::case::{Expected, InstructionAccount};
    use crate::case_module::case_module;
    use crate::case_module::tests::{naming, serialized_example};
    use crate::fixtures::{account, key};

    /// Verifies RQ-VER-063.
    #[test]
    fn edits_the_first_account_with_data_and_names_every_other() {
        let mut vector = serialized_example();
        vector.case.accounts[0].data.clear();
        vector.case.accounts.push(account(5, key(2), 0));
        vector.case.instruction_accounts = vec![
            InstructionAccount {
                account: 0,
                is_signer: false,
                is_writable: false,
            },
            InstructionAccount {
                account: 1,
                is_signer: false,
                is_writable: false,
            },
        ];
        let text = case_module(&vector);
        assert!(
            text.contains(
                "data_region_bytes = [ account_data_0, 128 ∷ drop 1 account_data_1 ] }) }"
            )
        );
        assert!(text.contains("      account_1,\n      account_2 ] }\n"));
        assert!(text.contains(
            "accounts = [ record account_0 { lamports = 18446744073709551616 }, account_1, \
             account_2 ] }"
        ));
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn puts_values_off_by_one_without_cutting_them() {
        let mut vector = serialized_example();
        if let Expected::Serialized(layout) = &mut vector.case.expected {
            layout.buffer_xxh64 = u64::MAX;
            layout.regions[0].size_bytes = u64::MAX;
            layout.account_addresses[0].key = u64::MAX;
        }
        vector.case.accounts[0].data[0] = u8::MAX;
        let text = case_module(&vector);
        assert!(text.contains("record layout { buffer_xxh64 = 0 }"));
        assert!(text.contains("size_bytes = 18446744073709551616;"));
        assert!(text.contains("key_address = 18446744073709551616;"));
        assert!(text.contains("data_region_bytes = [ 0 ∷ drop 1 account_data_0 ]"));
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn takes_the_least_key_that_no_account_has() {
        let ranked = |rank| Account {
            address: solana_address::Address::new_from_array(key_of_rank(rank)),
            ..account(9, key(2), 0)
        };
        assert_eq!(least_key_of_no_account(&[]), [0; 32]);
        assert_eq!(
            least_key_of_no_account(&[ranked(1), ranked(0), ranked(3)]),
            key_of_rank(2)
        );
        assert_eq!(key_of_rank(258)[30..], [1, 2]);
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn names_one_account_past_the_last_whatever_the_instruction_accounts() {
        let one_of_three = case_module(&naming(&[2]));
        assert!(one_of_three.contains(
            "\n      record { account_index = 3; is_signer = false; is_writable = false } \
             ∷ case.instruction_accounts }\n"
        ));
        let mut three_of_two = naming(&[1, 1, 0]);
        three_of_two.case.accounts.truncate(2);
        assert!(case_module(&three_of_two).contains(
            "\n      record { account_index = 2; is_signer = false; is_writable = false } \
             ∷ case.instruction_accounts }\n"
        ));
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn edits_the_data_of_the_account_that_the_first_entry_names() {
        let reordered = case_module(&naming(&[1, 0]));
        assert!(reordered.contains(
            "{ data_region_bytes = [ 128 ∷ drop 1 account_data_1, account_data_0 ] }) }\n"
        ));
        let repeated = case_module(&naming(&[2, 2]));
        assert!(repeated.contains(
            "{ data_region_bytes = [ 10 ∷ drop 1 account_data_2, account_data_2 ] }) }\n"
        ));
    }
}
