//! The markdown table generated from a record: the measured entries, the compute units of each of
//! their benchmark cases, the entries not measured, and what is not measured yet.

use crate::record::{
    EntryRecord, EntryResult, NOT_MEASURED, Record, ending_name, sbpf_version, text_bytes,
};
use crate::run::{Ending, Measurement};

/// The record as a markdown table. Every number names the runtime it ran on, and a run that emptied
/// the meter by a VM fault shows no compute units.
#[must_use]
pub fn record_table(record: &Record) -> String {
    let release = record.runtime.release();
    let mut lines = vec![
        "# Benchmark run".to_owned(),
        String::new(),
        format!(
            "Suite: `{}`. Runtime: {release}, features `{}`.",
            record.suite,
            short(&runner::bytes_text(&record.runtime.feature_list_sha256))
        ),
    ];
    let mut entries = Vec::new();
    let mut costs = Vec::new();
    let mut unmeasured = Vec::new();
    for entry in &record.entries {
        match &entry.result {
            EntryResult::Measured(measurement) => {
                entries.push(entry_row(entry, measurement, &release));
                costs.extend(cost_rows(entry, measurement, &release));
            }
            EntryResult::Failing(missed) => {
                unmeasured.extend(missed.iter().map(|miss| {
                    format!("{} failing: {} | {} |", lead(entry), miss.case, miss.reason)
                }));
            }
            EntryResult::NotBuilt(reason) => {
                unmeasured.push(format!("{} not built | {reason} |", lead(entry)));
            }
        }
    }
    section(
        &mut lines,
        "Entries",
        "| Program | Group | Entrant | sBPF | `.so` bytes | `.text` bytes | Refusals by the program | Runtime | Entrant commit | Toolchain |\n\
         |---|---|---|---|---:|---:|---:|---|---|---|",
        entries,
    );
    section(
        &mut lines,
        "Compute units",
        "| Program | Group | Entrant | Benchmark case | Ending | Compute units | Runtime |\n\
         |---|---|---|---|---|---:|---|",
        costs,
    );
    if !unmeasured.is_empty() {
        section(
            &mut lines,
            "Not measured, by the gate or the build",
            "| Program | Group | Entrant | Verdict | Why |\n|---|---|---|---|---|",
            unmeasured,
        );
    }
    lines.extend([
        String::new(),
        "## Not measured yet".to_owned(),
        String::new(),
    ]);
    lines.extend(NOT_MEASURED.iter().map(|reason| format!("- {reason}.")));
    lines.push(String::new());
    lines.join("\n")
}

fn section(lines: &mut Vec<String>, title: &str, head: &str, rows: Vec<String>) {
    lines.extend([String::new(), format!("## {title}"), String::new()]);
    lines.extend(head.lines().map(str::to_owned));
    lines.extend(rows);
}

fn lead(entry: &EntryRecord) -> String {
    format!(
        "| {} | {} | {} |",
        entry.program.name(),
        entry.program.group().name(),
        entry.entrant.name
    )
}

fn entry_row(entry: &EntryRecord, measurement: &Measurement, release: &str) -> String {
    let (by_program, refusals) = measurement.refusals_by_program();
    format!(
        "{} {} | {} | {} | {by_program} of {refusals} | {release} | `{}` | {} |",
        lead(entry),
        sbpf_version(measurement),
        measurement.so_bytes,
        text_bytes(measurement),
        short(&entry.pin.commit),
        entry.toolchain
    )
}

fn cost_rows<'a>(
    entry: &'a EntryRecord,
    measurement: &'a Measurement,
    release: &'a str,
) -> impl Iterator<Item = String> + 'a {
    measurement.costs.iter().map(move |cost| {
        let units = if cost.ending == Ending::VmFault {
            "not a cost".to_owned()
        } else {
            cost.compute_units.0.to_string()
        };
        format!(
            "{} {} | {} | {units} | {release} |",
            lead(entry),
            cost.case,
            ending_name(cost.ending)
        )
    })
}

fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::tests::{measured, record};
    use crate::run::Missed;

    /// Verifies RQ-VER-069.
    #[test]
    fn writes_the_runtime_on_every_row_of_numbers() {
        let table = record_table(&record(measured()));
        let rows: Vec<&str> = table
            .lines()
            .filter(|line| line.starts_with("| counter |"))
            .collect();
        assert_eq!(rows.len(), 4);
        assert!(
            rows.iter()
                .all(|row| row.contains("| Agave 4.3.2 (LiteSVM 0.18.4) |"))
        );
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn writes_each_entrys_sizes_version_and_own_refusals() {
        let table = record_table(&record(measured()));
        assert!(table.contains(
            "| counter | core | lean-svm-rust | v0 | 1696 | 576 | 1 of 2 | \
             Agave 4.3.2 (LiteSVM 0.18.4) | `bf70fd851ac6` | platform-tools v1.58 |"
        ));
        assert!(table.contains(
            "| counter | core | lean-svm-rust | increments-the-count | success | 32 | Agave 4.3.2 (LiteSVM 0.18.4) |"
        ));
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn writes_no_cost_for_a_run_that_emptied_the_meter() {
        let table = record_table(&record(measured()));
        assert!(table.contains(
            "| refuses-an-account-owned-by-another-program | meter emptied by a VM fault | not a cost |"
        ));
        assert!(!table.contains("200000"));
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn lists_a_failing_entry_with_its_case_and_no_numbers() {
        let failing = EntryResult::Failing(vec![Missed {
            case: "refuses-a-read-only-account".to_owned(),
            reason: "the run succeeded".to_owned(),
        }]);
        let table = record_table(&record(failing));
        assert!(table.contains(
            "| counter | core | lean-svm-rust | failing: refuses-a-read-only-account | the run succeeded |"
        ));
        assert!(!table.contains("| Agave 4.3.2 (LiteSVM 0.18.4) |"));
    }
}
