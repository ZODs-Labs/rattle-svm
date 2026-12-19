//! The benchmark that ADR-0018 decides: runs each entrant's program on every benchmark case of its
//! program's written spec (`verify/bench/specs/`) on the runner, measures an entry only when it
//! passes them all, and records what it measured, with the source, toolchain and runtime of every
//! number.

mod benchmark_case;
mod class;
mod elf;
mod entrant;
mod files;
mod gate;
mod manifest;
mod program;
mod record;
mod run;
mod specs;
mod table;

pub use benchmark_case::{BenchmarkCase, BenchmarkCaseError, Expected, read_benchmark_case};
pub use class::{ErrorClass, InstructionError};
pub use elf::{ElfError, SbpfVersion};
pub use entrant::{ENTRANTS, Encoding, Entrant, Entry};
pub use files::{FileError, MOST_FILE_BYTES, read_file, read_text};
pub use gate::{Miss, judge};
pub use manifest::{Manifest, ManifestError, read_manifest};
pub use program::{Group, PROGRAM_KEY, Program};
pub use record::{
    AGAVE_RELEASE, EntryRecord, EntryResult, Pin, Record, Runtime, read_pins, record_json,
};
pub use run::{CaseCost, Ending, Measurement, Missed, ending, measure};
pub use specs::{ReadCasesError, read_cases};
pub use table::record_table;

/// The pins of the entrants' code, as `verify/bench/fetch` reads them.
pub const PINS: &str = include_str!("../pins");
