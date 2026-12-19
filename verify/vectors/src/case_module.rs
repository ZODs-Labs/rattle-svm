//! The text of a case: one serialization vector written as `AnTT` data, with claims about the model
//! on it, in the form that seam S7 fixes (`docs/seams/cases.md`). It is text only: nothing here
//! knows the model, and the harness that decides the claims is no part of `verify/`.

mod text;
mod twins;

use crate::case::{Account, Case, Expected, Feature, Layout};
use crate::folder::Vector;
use text::{
    addresses_record, data_region_names, multi_line_records, names, numbers, one_line_records,
    region_record,
};
use twins::{DATA_TWIN, Twin, twins};

/// The project file of a folder of cases.
pub const PROJECT_FILE: &str = r#"{
  "name": "Cases",
  "mounts": {
    "Conformance": "/repo/theory/conformance",
    "native": "/rattle/antt/lib/native",
    "std": "/rattle/antt/lib"
  },
  "native-extensions": ["nat", "char", "string"]
}
"#;

/// The width past which a `use` line puts its names on a line of their own, as `antt fmt` does at 100
/// columns (Rattle's `antt/docs/surface-syntax.md`, line 341).
const LINE_COLUMNS: usize = 100;
/// The five claims of a serialized case, each with the comparator that decides it.
const CLAIMS: [(&str, &str); 5] = [
    ("allowed", "may_give_input"),
    ("hashed", "gives_recorded_hash"),
    ("regions", "gives_recorded_regions"),
    ("addresses", "gives_recorded_addresses"),
    ("holds_data", "gives_data_region_bytes"),
];
/// The comparators, in the order in which a serialized case imports them.
const COMPARATORS: [&str; 5] = [
    "gives_data_region_bytes",
    "gives_recorded_addresses",
    "gives_recorded_hash",
    "gives_recorded_regions",
    "may_give_input",
];

/// The name of a vector's case module.
#[must_use]
pub fn module_name(vector: &Vector) -> String {
    format!("Case_{}", vector.stem())
}

/// The root module of a folder of cases: a `pub mod` line for each vector, in the order given.
#[must_use]
pub fn root_module(vectors: &[Vector]) -> String {
    let header = "-- One case module for each serialization vector that the reader read, in the byte \
                  order of their file names.\n";
    if vectors.is_empty() {
        return header.to_owned();
    }
    let modules: Vec<String> = vectors
        .iter()
        .map(|vector| format!("pub mod {}", module_name(vector)))
        .collect();
    format!("{header}\n{}\n", modules.join("\n"))
}

/// The case module of a vector.
#[must_use]
pub fn case_module(vector: &Vector) -> String {
    let case = vector.case();
    let mut declarations = account_declarations(case.accounts());
    let mut has_data_twin = false;
    match case.expected() {
        Expected::Fails => {
            declarations.push(case_value(case, "fails"));
            declarations.push(claim("allowed", "may_give_input", "case", false));
        }
        Expected::Serialized(layout) => {
            declarations.push(layout_value(case, layout));
            declarations.push(case_value(case, "serialized layout"));
            declarations
                .extend(CLAIMS.map(|(name, comparator)| claim(name, comparator, "case", true)));
            let twins = twins(case, layout);
            has_data_twin = twins.iter().any(|twin| twin.name == DATA_TWIN);
            declarations.extend(twins.iter().flat_map(Twin::declarations));
        }
    }
    format!(
        "-- The case of serialization vector {}.fix. It copies its data: never keep it.\n\n{}\n\n{}\n",
        vector.stem(),
        imports(case, has_data_twin).join("\n"),
        declarations.join("\n\n")
    )
}

fn imports(case: &Case, has_data_twin: bool) -> Vec<String> {
    let has_accounts = !case.accounts().is_empty();
    let serialized = matches!(case.expected(), Expected::Serialized(_));
    let mut lines = Vec::new();
    let mut case_names = vec!["Case"];
    if has_accounts {
        case_names.insert(0, "Account");
    }
    case_names.extend(if serialized {
        ["Layout", "serialized"].as_slice()
    } else {
        ["fails"].as_slice()
    });
    lines.push(use_line("Conformance.Case", &case_names));
    let comparators = if serialized {
        COMPARATORS.as_slice()
    } else {
        ["may_give_input"].as_slice()
    };
    lines.push(use_line("Conformance.Comparators", comparators));
    if has_accounts {
        lines.push(use_line("Prim.Native.Nat", &["ℕ"]));
    }
    if has_data_twin {
        lines.push(use_line("native.List", &["drop"]));
    }
    let booleans = if serialized || says_true(case) {
        ["false", "true"].as_slice()
    } else {
        ["false"].as_slice()
    };
    lines.push(use_line("std.Bool", booleans));
    let lists = if has_accounts {
        ["List", "[]", "◌∷◌"].as_slice()
    } else {
        ["[]", "◌∷◌"].as_slice()
    };
    lines.push(use_line("std.List", lists));
    lines.push(use_line("std.Path", &["refl", "◌≡◌"]));
    lines
}

/// Whether a case that fails writes `true` anywhere: in a flag of an account or of its input.
fn says_true(case: &Case) -> bool {
    case.accounts().iter().any(|account| account.executable)
        || case
            .instruction_accounts()
            .iter()
            .any(|entry| entry.is_signer || entry.is_writable)
        || case.enables(Feature::DirectAccountPointersInProgramInput)
}

fn use_line(module: &str, names: &[&str]) -> String {
    let names = names.join(", ");
    let line = format!("from {module} use {names}");
    if line.chars().count() > LINE_COLUMNS {
        format!("from {module} use\n    {names}")
    } else {
        line
    }
}

fn account_declarations(accounts: &[Account]) -> Vec<String> {
    accounts
        .iter()
        .enumerate()
        .flat_map(|(j, account)| {
            [
                format!(
                    "abbrev pub account_data_{j} : List ℕ\naccount_data_{j} = {}",
                    numbers(&account.data, 4)
                ),
                format!(
                    "abbrev pub account_{j} : Account\naccount_{j} = record {{\n    address = {};\n    \
                     lamports = {};\n    is_executable = {};\n    owner = {};\n    data_bytes = \
                     account_data_{j} }}",
                    numbers(&account.address.to_bytes(), 8),
                    account.lamports,
                    account.executable,
                    numbers(&account.owner.to_bytes(), 8)
                ),
            ]
        })
        .collect()
}

fn layout_value(case: &Case, layout: &Layout) -> String {
    let regions: Vec<String> = layout.regions.iter().map(region_record).collect();
    let addresses: Vec<String> = layout
        .account_addresses
        .iter()
        .map(|addresses| addresses_record(addresses, u128::from(addresses.key), 6))
        .collect();
    format!(
        "abbrev pub layout : Layout\nlayout = record {{\n    buffer_xxh64 = {};\n    regions = {};\n    \
         account_addresses = {};\n    data_region_bytes = {} }}",
        layout.buffer_xxh64,
        one_line_records(&regions, 6),
        multi_line_records(&addresses),
        names(&data_region_names(case))
    )
}

fn case_value(case: &Case, expected: &str) -> String {
    let accounts: Vec<String> = (0..case.accounts().len())
        .map(|j| format!("account_{j}"))
        .collect();
    let instruction_accounts: Vec<String> = case
        .instruction_accounts()
        .iter()
        .map(|entry| {
            format!(
                "record {{ account_index = {}; is_signer = {}; is_writable = {} }}",
                entry.account_index(),
                entry.is_signer,
                entry.is_writable
            )
        })
        .collect();
    format!(
        "abbrev pub case : Case\ncase = record {{\n    program_id = {};\n    accounts = {};\n    \
         instruction_accounts = {};\n    instruction_data = {};\n    has_account_pointers = {};\n    \
         expected = {expected} }}",
        numbers(&case.program_id().to_bytes(), 8),
        names(&accounts),
        one_line_records(&instruction_accounts, 6),
        numbers(case.instruction_data(), 8),
        case.enables(Feature::DirectAccountPointersInProgramInput)
    )
}

fn claim(name: &str, comparator: &str, subject: &str, holds: bool) -> String {
    format!("pub {name} : {comparator} {subject} ≡ {holds}\n{name} = refl")
}

#[cfg(test)]
pub(crate) mod tests {
    use super::text::numbers;
    use super::*;
    use crate::case::{AccountAddresses, InstructionAccount, Region};
    use crate::fixtures::{account, case, key};
    use std::fs;
    use std::path::Path;

    /// The fenced block that follows the first line of the seam that starts with `heading`.
    pub(crate) fn seam_block(heading: &str) -> String {
        let seam = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/seams/cases.md");
        let seam = fs::read_to_string(seam).unwrap();
        let after = &seam[seam.find(heading).unwrap()..];
        let fence = after.find("\n```").unwrap() + 1;
        let body = &after[fence + after[fence..].find('\n').unwrap() + 1..];
        body[..=body.find("\n```").unwrap()].to_owned()
    }

    fn address_space_only() -> Vec<u64> {
        vec![
            Feature::VirtualAddressSpaceAdjustments.prefix(),
            Feature::AccountDataDirectMapping.prefix(),
        ]
    }

    /// The seam's example of a serialized case, with two accounts and one instruction account.
    pub(crate) fn serialized_example() -> Vector {
        let accounts = vec![
            Account {
                lamports: 1_000_000,
                data: vec![7, 0, 255],
                ..account(1, key(2), 0)
            },
            Account {
                lamports: 1,
                executable: true,
                data: vec![127, 69, 76, 70],
                ..account(2, key(3), 0)
            },
        ];
        let mut case = case(accounts, &[(0, true, true)], 0);
        case.program_id = key(2);
        case.instruction_data = vec![1, 2];
        case.feature_prefixes = address_space_only();
        let region = |vm_address, size_bytes| Region {
            vm_address,
            size_bytes,
            is_writable: true,
        };
        case.expected = Expected::Serialized(Layout {
            buffer_xxh64: 1_234_567_890_123_456_789,
            regions: vec![
                region(17_179_869_184, 96),
                region(17_179_869_280, 3),
                region(17_179_879_523, 55),
            ],
            account_addresses: vec![AccountAddresses {
                original_data_bytes: 3,
                data: 17_179_869_280,
                key: 17_179_869_200,
                lamports: 17_179_869_264,
                owner: 17_179_869_232,
            }],
        });
        Vector {
            stem: "0123456789abcdef0123456789abcdef01234567_7".to_owned(),
            case,
        }
    }

    /// The seam's example of a case that fails: the program is none of its accounts.
    pub(crate) fn failing_example() -> Vector {
        let mut case = case(
            vec![Account {
                lamports: 0,
                ..account(1, key(2), 0)
            }],
            &[],
            0,
        );
        case.program_id = key(2);
        case.feature_prefixes = address_space_only();
        Vector {
            stem: "fedcba9876543210fedcba9876543210fedcba98_8".to_owned(),
            case,
        }
    }

    /// The seam's serialized example with a third account, whose data is `[ 9, 9 ]`, and instruction accounts that
    /// name the accounts in `order`, so that an instruction account's index and its position differ.
    pub(crate) fn naming(order: &[usize]) -> Vector {
        let mut vector = serialized_example();
        vector.case.accounts.push(Account {
            data: vec![9, 9],
            ..account(5, key(2), 0)
        });
        vector.case.instruction_accounts = order
            .iter()
            .map(|&account| InstructionAccount {
                account,
                is_signer: false,
                is_writable: false,
            })
            .collect();
        vector
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn writes_the_seams_example_of_a_case_that_fails_byte_for_byte() {
        assert_eq!(
            case_module(&failing_example()),
            seam_block("`src/Case_fedcba9876543210fedcba9876543210fedcba98_8.antt`")
        );
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn writes_the_seams_root_module_and_project_file() {
        let vectors = [serialized_example(), failing_example()];
        assert_eq!(root_module(&vectors), seam_block("`src/Lib.antt`:"));
        assert_eq!(PROJECT_FILE, seam_block("The project file is this text"));
        assert_eq!(
            root_module(&[]),
            "-- One case module for each serialization vector that the reader read, in the byte \
             order of their file names.\n"
        );
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn breaks_a_list_of_numbers_after_every_32() {
        let bytes: Vec<u8> = (0..70).collect();
        let text = numbers(&bytes, 4);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("[ 0, 1, ") && lines[0].ends_with(", 31,"));
        assert!(lines[1].starts_with("    32, ") && lines[1].ends_with(", 63,"));
        assert_eq!(lines[2], "    64, 65, 66, 67, 68, 69 ]");
        assert_eq!(numbers(&[], 4), "[]");
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn gives_each_instruction_account_the_data_of_the_account_it_names() {
        let repeated = case_module(&naming(&[2, 2]));
        assert!(
            repeated.contains("    data_region_bytes = [ account_data_2, account_data_2 ] }\n")
        );
        let reordered = case_module(&naming(&[1, 0]));
        assert!(
            reordered.contains("    data_region_bytes = [ account_data_1, account_data_0 ] }\n")
        );
        assert!(reordered.contains(
            "    instruction_accounts = [\n      \
             record { account_index = 1; is_signer = false; is_writable = false },\n      \
             record { account_index = 0; is_signer = false; is_writable = false } ];\n"
        ));
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn says_true_in_a_case_that_fails_only_when_a_flag_is_true() {
        let quiet = case_module(&failing_example());
        assert!(quiet.contains("\nfrom std.Bool use false\n"));
        let mut loud = failing_example();
        loud.case.accounts[0].executable = true;
        assert!(case_module(&loud).contains("\nfrom std.Bool use false, true\n"));
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn writes_the_seams_serialized_example_byte_for_byte() {
        assert_eq!(
            case_module(&serialized_example()),
            seam_block("`src/Case_0123456789abcdef0123456789abcdef01234567_7.antt`")
        );
    }

    /// Verifies RQ-VER-063.
    #[test]
    fn writes_only_the_twins_whose_condition_holds() {
        let mut bare = serialized_example();
        bare.case.accounts.clear();
        bare.case.instruction_accounts.clear();
        if let Expected::Serialized(layout) = &mut bare.case.expected {
            layout.regions.clear();
            layout.account_addresses.clear();
        }
        let text = case_module(&bare);
        for twin in [
            "twin_index_past_accounts",
            "twin_instruction_byte_past_255",
            "twin_program_not_an_account",
            "twin_hash_off_by_one",
        ] {
            assert!(text.contains(&format!("pub {twin}_refused : ")), "{twin}");
        }
        for twin in [
            "twin_owner_of_31_bytes",
            "twin_lamports_past_u64",
            "twin_data_byte_past_255",
            "twin_region_off_by_one",
            "twin_address_off_by_one",
            DATA_TWIN,
        ] {
            assert!(!text.contains(twin), "{twin}");
        }
        assert!(text.contains("\nfrom Conformance.Case use Case, Layout, serialized\n"));
        assert!(text.contains("\nfrom std.List use [], ◌∷◌\n"));
        assert!(!text.contains("native.List") && !text.contains("Prim.Native.Nat"));
        assert!(text.contains("    accounts = [];\n    instruction_accounts = [];\n"));
    }
}
