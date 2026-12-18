//! What a run did, in the terms of the trace format (`docs/seams/trace.md`).

use solana_account::Account;
use solana_address::Address;
use solana_instruction::AccountMeta;

/// One run of one instruction: what went in, what the program did, and how the run ended.
///
/// `outcome` holds the final states on success, for the same keys in the same order as `accounts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trace {
    /// The instruction and its program, as the runtime ran them.
    pub input: Input,
    /// The state of each distinct account the instruction names, before the run.
    pub accounts: Vec<KeyedAccount>,
    /// Each log entry the program wrote and each call it made, in the order the runtime recorded them.
    pub events: Vec<Event>,
    /// Success with the final states, or the error the runtime gave.
    pub outcome: Outcome,
    /// The compute units the run used.
    pub compute_units: ComputeUnits,
}

/// The instruction a run executed, and the code that ran it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    /// The program that the instruction calls.
    pub program: Address,
    /// The loader that owns the program.
    pub loader: Address,
    /// The SHA-256 of the ELF that the runtime runs for the program.
    pub elf_sha256: [u8; 32],
    /// The instruction data.
    pub data: Vec<u8>,
    /// The most compute units the run may use.
    pub compute_unit_limit: ComputeUnits,
    /// The instruction's account list, in order, with repeats as given.
    pub accounts: Vec<AccountMeta>,
}

/// An account's state together with its key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyedAccount {
    /// The account's key.
    pub pubkey: Address,
    /// The account's state.
    pub account: Account,
}

/// A count of compute units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ComputeUnits(pub u64);

/// The depth of a program on the runtime's call stack: 1 for the instruction's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Depth(pub u8);

/// Something the program did that a trace records in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A log entry the program wrote.
    Log(Log),
    /// A call to another program.
    Invoke(Invoke),
}

/// A log entry the program wrote, whole, with its prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log {
    /// The depth of the program that wrote it.
    pub depth: Depth,
    /// The program that wrote it.
    pub program: Address,
    /// The runtime's log entry.
    pub text: String,
}

/// A call to another program, as its request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invoke {
    /// The callee's depth, 2 or more.
    pub depth: Depth,
    /// The callee.
    pub program: Address,
    /// The keys of the callee's account list, in order, with repeats.
    pub accounts: Vec<Address>,
    /// The callee's instruction data.
    pub data: Vec<u8>,
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The instruction succeeded, and these are the final states of the accounts it names.
    Success {
        /// The final states, in the order of the trace's `accounts`.
        finish: Vec<KeyedAccount>,
    },
    /// The runtime gave an error, and every account keeps its state before the run.
    Failure {
        /// The runtime's error.
        error: ErrorValue,
    },
}

/// A runtime error in the shape that Serde's externally tagged form gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorValue {
    /// An integer field.
    Integer(u64),
    /// A key that a field names.
    Key(Address),
    /// A variant of an error enum, with its fields.
    Variant {
        /// The variant's name.
        name: &'static str,
        /// Its fields.
        fields: Fields,
    },
}

/// The fields of an error variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fields {
    /// No fields.
    Unit,
    /// One unnamed field.
    Newtype(Box<ErrorValue>),
    /// Several unnamed fields, in order.
    Tuple(Vec<ErrorValue>),
    /// Named fields, in declaration order.
    Struct(Vec<NamedField>),
}

/// A named field of an error variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedField {
    /// The field's name.
    pub name: &'static str,
    /// Its value.
    pub value: ErrorValue,
}
