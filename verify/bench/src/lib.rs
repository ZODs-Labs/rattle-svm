//! The benchmark that ADR-0018 decides: runs each entrant's program on every benchmark case of its
//! program's written spec (`verify/bench/specs/`) on the runner, measures an entry only when it
//! passes them all, and records what it measured, with the source, toolchain and runtime of every
//! number.

mod class;

pub use class::{ErrorClass, InstructionError};
