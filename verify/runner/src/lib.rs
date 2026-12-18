//! The Runner port: what a run of one instruction is given, and the trace it prints in the trace
//! format, seam S5 (`docs/seams/trace.md`).

mod encoding;
mod error_shape;
pub mod json;
mod request;
mod request_file;
mod runtime_log;
mod s5;
mod trace;

pub use encoding::bytes_text;
pub use error_shape::{Unrepresentable, error_value};
pub use request::{Program, Request, RequestError};
pub use request_file::{Expected, LineProblem, ReadError, read_request};
pub use runtime_log::{PairingError, read_log};
pub use s5::render;
pub use trace::{
    ComputeUnits, Depth, ErrorValue, Event, Fields, Input, Invoke, KeyedAccount, Log, NamedField,
    Outcome, Trace,
};

/// A runtime that runs one instruction and reports what the program did.
pub trait Runner {
    /// Why a run gave no trace.
    type Error: std::error::Error;

    /// Deploys `programs`, runs `request`, and returns the trace of the run.
    ///
    /// # Errors
    /// When the runtime refuses a program or the request, or reports a run that a trace cannot
    /// describe.
    fn run(&self, request: &Request, programs: &[Program]) -> Result<Trace, Self::Error>;
}
