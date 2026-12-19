//! How the text of a case writes lists and records, one written form each.

use crate::case::{AccountAddresses, Case, Region};

/// How many numbers one line of a list holds.
const NUMBERS_PER_LINE: usize = 32;

/// For each instruction account, the name of the data of the account it names.
pub(super) fn data_region_names(case: &Case) -> Vec<String> {
    case.instruction_accounts()
        .iter()
        .map(|entry| format!("account_data_{}", entry.account_index()))
        .collect()
}

pub(super) fn region_record(region: &Region) -> String {
    region_text(region, u128::from(region.size_bytes))
}

pub(super) fn region_text(region: &Region, size_bytes: u128) -> String {
    format!(
        "record {{ vm_address = {}; size_bytes = {size_bytes}; is_writable = {} }}",
        region.vm_address, region.is_writable
    )
}

/// One instruction account's recorded addresses, over six lines, its first indented by `indent`.
pub(super) fn addresses_record(
    addresses: &AccountAddresses,
    key_address: u128,
    indent: usize,
) -> String {
    let outer = " ".repeat(indent);
    let inner = " ".repeat(indent + 2);
    format!(
        "{outer}record {{\n{inner}key_address = {key_address};\n{inner}owner_address = {};\n\
         {inner}lamports_address = {};\n{inner}data_address = {};\n{inner}original_data_bytes = {} }}",
        addresses.owner, addresses.lamports, addresses.data, addresses.original_data_bytes
    )
}

/// A list of numbers, 32 to a line, each line after the first indented by `indent`.
pub(super) fn numbers(items: &[u8], indent: usize) -> String {
    if items.is_empty() {
        return "[]".to_owned();
    }
    let lines: Vec<String> = items
        .chunks(NUMBERS_PER_LINE)
        .map(|line| {
            line.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .collect();
    format!("[ {} ]", lines.join(&format!(",\n{}", " ".repeat(indent))))
}

/// A list of names, on one line.
pub(super) fn names(items: &[String]) -> String {
    if items.is_empty() {
        "[]".to_owned()
    } else {
        format!("[ {} ]", items.join(", "))
    }
}

/// A list of records that each fit on a line: on the field's line when there is at most one,
/// else one to a line, each indented by `indent`.
pub(super) fn one_line_records(records: &[String], indent: usize) -> String {
    match records {
        [] => "[]".to_owned(),
        [only] => format!("[ {only} ]"),
        _ => {
            let pad = " ".repeat(indent);
            let lines: Vec<String> = records
                .iter()
                .map(|record| format!("{pad}{record}"))
                .collect();
            format!("[\n{} ]", lines.join(",\n"))
        }
    }
}

/// A list of records that each take several lines and carry their own indentation.
pub(super) fn multi_line_records(records: &[String]) -> String {
    if records.is_empty() {
        "[]".to_owned()
    } else {
        format!("[\n{} ]", records.join(",\n"))
    }
}
