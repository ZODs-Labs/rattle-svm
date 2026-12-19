//! The record of a run of the benchmark, written as JSON in the trace format's one written form.

use crate::entrant::Entrant;
use crate::program::Program;
use crate::run::{CaseCost, Ending, Measurement, Missed};
use runner::json::{self, Member, Value};

/// Agave's program runtime as `verify/Cargo.lock` pins it, written here because a build cannot read
/// the lock; a test checks that the two agree.
pub const AGAVE_RELEASE: &str = "4.3.2";

/// What the benchmark cannot measure yet, and why, as ADR-0018's details list the measures.
pub const NOT_MEASURED: [&str; 4] = [
    "the program's own compute units, less those of the programs it calls and of each system \
     call's fixed charge: the runner reports only the instruction's total",
    "peak stack frames: the runner keeps no trace of the VM's frames",
    "peak heap: the runner keeps no trace of the program's allocations",
    "return data: the trace format does not record it, so a spec's \"no return data\" is not checked",
];

/// One run of the benchmark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The commit of this repository that the suite and the harness came from.
    pub suite: String,
    /// The runtime every case ran on.
    pub runtime: Runtime,
    /// Each entry, in the order of the entrants and their entries.
    pub entries: Vec<EntryRecord>,
}

/// The runtime every case ran on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runtime {
    /// The release of Agave's program runtime.
    pub agave: &'static str,
    /// The version of `LiteSVM` that wraps it.
    pub litesvm: &'static str,
    /// The SHA-256 of the active feature list, as the runner's environment record gives it.
    pub feature_list_sha256: [u8; 32],
}

/// A line of `verify/bench/pins`: where an entrant's code was fetched from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    /// The line's name.
    pub name: String,
    /// The repository.
    pub url: String,
    /// The commit fetched.
    pub commit: String,
    /// The SHA-256 of its files, as `verify/fetch` computes it.
    pub tree_sha256: String,
}

/// One entry of one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryRecord {
    /// The entrant.
    pub entrant: Entrant,
    /// The program it enters.
    pub program: Program,
    /// Where its code came from.
    pub pin: Pin,
    /// The toolchain that built it, as its build wrote it.
    pub toolchain: String,
    /// What the run found.
    pub result: EntryResult,
}

/// What a run found for one entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryResult {
    /// It passed every case, and this is what it costs.
    Measured(Measurement),
    /// It missed these cases, so it has no numbers.
    Failing(Vec<Missed>),
    /// It has no program to run, for this reason.
    NotBuilt(String),
}

/// Reads `verify/bench/pins`: one line per repository, its name, URL, commit and tree hash.
///
/// # Errors
/// The number, from 1, of the first line that does not have four fields.
pub fn read_pins(text: &str) -> Result<Vec<Pin>, usize> {
    let pin = |(index, line): (usize, &str)| match line.split_whitespace().collect::<Vec<_>>()[..] {
        [name, url, commit, tree] => Ok(Pin {
            name: name.to_owned(),
            url: url.to_owned(),
            commit: commit.to_owned(),
            tree_sha256: tree.to_owned(),
        }),
        _ => Err(index + 1),
    };
    text.lines().enumerate().map(pin).collect()
}

pub(crate) fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

fn object(members: Vec<(&str, Value)>) -> Value {
    Value::Object(
        members
            .into_iter()
            .map(|(name, value)| Member {
                name: name.to_owned(),
                value,
            })
            .collect(),
    )
}

impl Runtime {
    /// The runtime's name as every number in a record and a table carries it.
    #[must_use]
    pub fn release(&self) -> String {
        format!("Agave {} (LiteSVM {})", self.agave, self.litesvm)
    }
}

/// The record as one line of JSON, ended by a line feed.
#[must_use]
pub fn record_json(record: &Record) -> String {
    let runtime = object(vec![
        ("release", text(&record.runtime.release())),
        ("agave", text(record.runtime.agave)),
        ("litesvm", text(record.runtime.litesvm)),
        (
            "feature_list_sha256",
            text(&runner::bytes_text(&record.runtime.feature_list_sha256)),
        ),
    ]);
    let entries = record
        .entries
        .iter()
        .map(|entry| entry_json(entry, &record.runtime.release()));
    let not_measured = NOT_MEASURED.iter().map(|reason| text(reason));
    let value = object(vec![
        ("suite", text(&record.suite)),
        ("runtime", runtime),
        ("entries", Value::List(entries.collect())),
        ("not_measured", Value::List(not_measured.collect())),
    ]);
    format!("{}\n", json::render(&value))
}

fn entry_json(entry: &EntryRecord, release: &str) -> Value {
    let pin = object(vec![
        ("name", text(&entry.pin.name)),
        ("url", text(&entry.pin.url)),
        ("commit", text(&entry.pin.commit)),
        ("tree_sha256", text(&entry.pin.tree_sha256)),
    ]);
    let mut members = vec![
        ("entrant", text(entry.entrant.name)),
        ("program", text(entry.program.name())),
        ("group", text(entry.program.group().name())),
        ("source", pin),
        ("toolchain", text(&entry.toolchain)),
    ];
    members.extend(result_json(&entry.result, release));
    object(members)
}

fn result_json(result: &EntryResult, release: &str) -> Vec<(&'static str, Value)> {
    match result {
        EntryResult::Measured(measurement) => {
            let costs = measurement
                .costs
                .iter()
                .map(|cost| cost_json(cost, release));
            let (by_program, refusals) = measurement.refusals_by_program();
            vec![
                ("verdict", text("measured")),
                (
                    "elf_sha256",
                    text(&runner::bytes_text(&measurement.elf_sha256)),
                ),
                ("so_bytes", text(&measurement.so_bytes.to_string())),
                ("text_bytes", text(&text_bytes(measurement))),
                ("sbpf_version", text(&sbpf_version(measurement))),
                ("refusals", text(&refusals.to_string())),
                ("refusals_by_program", text(&by_program.to_string())),
                ("cases", Value::List(costs.collect())),
            ]
        }
        EntryResult::Failing(missed) => {
            let missed = missed.iter().map(|miss| {
                object(vec![
                    ("case", text(&miss.case)),
                    ("reason", text(&miss.reason)),
                ])
            });
            vec![
                ("verdict", text("failing")),
                ("missed", Value::List(missed.collect())),
            ]
        }
        EntryResult::NotBuilt(reason) => {
            vec![("verdict", text("not built")), ("reason", text(reason))]
        }
    }
}

/// A benchmark case's cost; a run that emptied the meter by a VM fault has no compute units, since
/// they would be the limit, not a cost.
fn cost_json(cost: &CaseCost, release: &str) -> Value {
    let mut members = vec![
        ("case", text(&cost.case)),
        ("data", text(&runner::bytes_text(&cost.data))),
        ("ending", text(ending_name(cost.ending))),
    ];
    if cost.ending != Ending::VmFault {
        members.push(("compute_units", text(&cost.compute_units.0.to_string())));
    }
    members.push(("runtime", text(release)));
    object(members)
}

/// How a benchmark case's run ended, in words.
#[must_use]
pub const fn ending_name(ending: Ending) -> &'static str {
    match ending {
        Ending::Success => "success",
        Ending::RefusedByProgram => "refused by the program",
        Ending::RefusedByRuntime => "refused by the runtime",
        Ending::VmFault => "meter emptied by a VM fault",
    }
}

/// The `.text` bytes of an entry, or why they are unknown.
#[must_use]
pub fn text_bytes(measurement: &Measurement) -> String {
    match &measurement.text_bytes {
        Ok(bytes) => bytes.to_string(),
        Err(error) => format!("unknown: {error}"),
    }
}

/// The sBPF version of an entry, or why it is unknown.
#[must_use]
pub fn sbpf_version(measurement: &Measurement) -> String {
    match &measurement.sbpf_version {
        Ok(version) => version.to_string(),
        Err(error) => format!("unknown: {error}"),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::elf::SbpfVersion;
    use crate::entrant::ENTRANTS;
    use runner::ComputeUnits;

    fn pin() -> Pin {
        Pin {
            name: "lean-svm".to_owned(),
            url: "https://example.invalid/lean-svm.git".to_owned(),
            commit: "bf70fd851ac6af9413146d3ec0c1c232a9a2b004".to_owned(),
            tree_sha256: "ab".repeat(32),
        }
    }

    /// A record of our own with one entry, lean-svm's Rust counter, ending as `result` says.
    pub(crate) fn record(result: EntryResult) -> Record {
        Record {
            suite: "0123456789abcdef0123456789abcdef01234567".to_owned(),
            runtime: Runtime {
                agave: AGAVE_RELEASE,
                litesvm: "0.18.4",
                feature_list_sha256: [0xcd; 32],
            },
            entries: vec![EntryRecord {
                entrant: ENTRANTS[3],
                program: Program::Counter,
                pin: pin(),
                toolchain: "platform-tools v1.58".to_owned(),
                result,
            }],
        }
    }

    fn cost(case: &str, ending: Ending, units: u64) -> CaseCost {
        CaseCost {
            case: case.to_owned(),
            data: vec![1],
            ending,
            compute_units: ComputeUnits(units),
        }
    }

    /// A measured counter: a success, a refusal by the program and a VM fault.
    pub(crate) fn measured() -> EntryResult {
        EntryResult::Measured(Measurement {
            elf_sha256: [0xef; 32],
            so_bytes: 1696,
            text_bytes: Ok(576),
            sbpf_version: Ok(SbpfVersion(0)),
            costs: vec![
                cost("increments-the-count", Ending::Success, 32),
                cost("refuses-no-account", Ending::RefusedByProgram, 5),
                cost(
                    "refuses-an-account-owned-by-another-program",
                    Ending::VmFault,
                    200_000,
                ),
            ],
        })
    }

    /// Verifies RQ-VER-069.
    #[test]
    fn names_the_agave_release_that_the_lock_file_pins() {
        let lock = include_str!("../../Cargo.lock");
        assert!(lock.contains(&format!(
            "name = \"solana-program-runtime\"\nversion = \"{AGAVE_RELEASE}\"\n"
        )));
    }

    /// Verifies RQ-VER-069.
    #[test]
    fn finds_a_pin_for_every_entrant() {
        let pins = read_pins(include_str!("../pins")).unwrap();
        for entrant in ENTRANTS {
            assert!(
                pins.iter().any(|pin| pin.name == entrant.source),
                "{}",
                entrant.name
            );
        }
    }

    /// Verifies RQ-VER-069.
    #[test]
    fn refuses_a_pins_line_without_four_fields() {
        assert_eq!(read_pins("a b c d\na b c\n"), Err(2));
    }

    /// Verifies RQ-VER-069.
    #[test]
    fn records_with_each_compute_unit_count_the_runtime_and_the_source() {
        let json = record_json(&record(measured()));
        assert!(json.ends_with("}\n") && json.lines().count() == 1);
        assert!(json.contains(
            r#"{"case":"increments-the-count","data":"01","ending":"success","compute_units":"32","runtime":"Agave 4.3.2 (LiteSVM 0.18.4)"}"#
        ));
        assert!(json.contains(r#""commit":"bf70fd851ac6af9413146d3ec0c1c232a9a2b004""#));
        assert!(json.contains(r#""toolchain":"platform-tools v1.58""#));
        assert!(json.contains(r#""not_measured":["the program's own compute units"#));
        assert!(json.contains("return data: the trace format does not record it"));
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn records_the_sizes_the_sbpf_version_and_who_refused() {
        let json = record_json(&record(measured()));
        assert!(json.contains(
            r#""so_bytes":"1696","text_bytes":"576","sbpf_version":"v0","refusals":"2","refusals_by_program":"1""#
        ));
        assert!(json.contains(r#""ending":"refused by the program","compute_units":"5""#));
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn records_no_cost_for_a_run_that_emptied_the_meter() {
        let json = record_json(&record(measured()));
        assert!(json.contains(
            r#"{"case":"refuses-an-account-owned-by-another-program","data":"01","ending":"meter emptied by a VM fault","runtime":"#
        ));
        assert!(!json.contains("200000"));
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn records_a_failing_entry_with_its_case_and_no_numbers() {
        let failing = EntryResult::Failing(vec![Missed {
            case: "refuses-a-read-only-account".to_owned(),
            reason: "the run succeeded".to_owned(),
        }]);
        let json = record_json(&record(failing));
        assert!(
            json.contains(r#""verdict":"failing","missed":[{"case":"refuses-a-read-only-account""#)
        );
        assert!(!json.contains("compute_units"));
    }
}
