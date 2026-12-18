//! Why a vector was not read: what is wrong, and where in the vector.

use crate::decode::ENTRY_POINT;
use crate::wire::WireError;
use std::fmt;

/// Where in a vector a refusal points: a message of the schema, one of its fields, and the byte
/// where that field starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// The message, as the schema names it.
    pub message: &'static str,
    /// The field, as the schema names it.
    pub field: &'static str,
    /// Where the field starts, counted from the vector's first byte.
    pub at: usize,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{} at byte {}", self.message, self.field, self.at)
    }
}

/// Why a vector was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The bytes are not Protobuf.
    Wire(WireError),
    /// A message has a field that the pinned schema does not define.
    UnknownField {
        /// The message.
        message: &'static str,
        /// The field's number.
        number: u32,
        /// Where the field starts.
        at: usize,
    },
    /// A field's wire type is not the one its type in the schema has.
    WrongWireType(Place),
    /// A field that the schema allows once appears again.
    Repeated(Place),
    /// A bool is neither 0 nor 1.
    NotABool(Place, u64),
    /// A `uint32` holds more than 32 bits.
    TooLarge(Place, u64),
    /// An address is not 32 bytes long.
    NotAnAddress(Place, usize),
    /// Packed `fixed64` values whose length is not a multiple of 8.
    PackedLength(Place, usize),
    /// A string that is not UTF-8.
    NotText(Place),
    /// A field that a case cannot do without is absent.
    Missing {
        /// The message.
        message: &'static str,
        /// The absent field.
        field: &'static str,
    },
    /// The vector names another harness's entry point.
    NotSerialization(String),
    /// An input account gives a hash of its data where the data belongs.
    DataHashInInput(Place),
    /// An instruction account names an account the case does not give.
    NoSuchAccount {
        /// The instruction account, counted from 0.
        instruction_account: usize,
        /// The account it names.
        index: u32,
        /// How many accounts the case gives.
        accounts: usize,
    },
    /// The expected result says serialization fails, yet gives a layout.
    FailureWithLayout,
    /// The expected layout gives addresses for another number of accounts than the instruction has.
    AddressCount {
        /// How many the layout gives.
        given: usize,
        /// How many instruction accounts there are.
        instruction_accounts: usize,
    },
}

impl Refusal {
    /// A short name for the kind of refusal, the same for every vector refused this way.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Wire(_) => "not Protobuf",
            Self::UnknownField { .. } => "a field the schema does not define",
            Self::WrongWireType(_) => "a field of the wrong wire type",
            Self::Repeated(_) => "a field given twice",
            Self::NotABool(..) => "a bool other than 0 or 1",
            Self::TooLarge(..) => "a uint32 out of range",
            Self::NotAnAddress(..) => "an address that is not 32 bytes",
            Self::PackedLength(..) => "packed values of a broken length",
            Self::NotText(_) => "a string that is not UTF-8",
            Self::Missing { .. } => "a field missing",
            Self::NotSerialization(_) => "another harness's vector",
            Self::DataHashInInput(_) => "an input account without its data",
            Self::NoSuchAccount { .. } => "an instruction account naming no account",
            Self::FailureWithLayout => "a failure that gives a layout",
            Self::AddressCount { .. } => "a layout for another number of accounts",
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wire(error) => write!(f, "not Protobuf: {error}"),
            Self::UnknownField {
                message,
                number,
                at,
            } => write!(
                f,
                "{message} has field {number} at byte {at}, which protosol v19.0.0 does not define; \
                 the vectors and the pinned schema disagree"
            ),
            Self::WrongWireType(place) => {
                write!(
                    f,
                    "{place} has a wire type that its type in the schema cannot have"
                )
            }
            Self::Repeated(place) => write!(f, "{place} appears again; the schema allows it once"),
            Self::NotABool(place, value) => write!(f, "{place} is {value}, not a bool's 0 or 1"),
            Self::TooLarge(place, value) => {
                write!(f, "{place} is {value}, more than a uint32 holds")
            }
            Self::NotAnAddress(place, length) => {
                write!(f, "{place} is {length} bytes long; an address is 32")
            }
            Self::PackedLength(place, length) => {
                write!(
                    f,
                    "{place} packs {length} bytes, which is not a whole number of fixed64s"
                )
            }
            Self::NotText(place) => write!(f, "{place} is not UTF-8"),
            Self::Missing { .. }
            | Self::NotSerialization(_)
            | Self::DataHashInInput(_)
            | Self::NoSuchAccount { .. }
            | Self::FailureWithLayout
            | Self::AddressCount { .. } => self.fmt_case_problem(f),
        }
    }
}

impl Refusal {
    /// Writes the refusals about what a case holds; the wire and schema ones are written above.
    fn fmt_case_problem(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing { message, field } => write!(f, "{message} has no {field}"),
            Self::NotSerialization(entry_point) => write!(
                f,
                "the vector names the entry point {entry_point:?}, not {ENTRY_POINT:?}; \
                 it is not a serialization vector"
            ),
            Self::DataHashInInput(place) => write!(
                f,
                "{place} gives a hash of the account's data; an input account must give the data"
            ),
            Self::NoSuchAccount {
                instruction_account,
                index,
                accounts,
            } => write!(
                f,
                "instruction account {instruction_account} names account {index}, \
                 but the case gives {accounts} accounts"
            ),
            Self::FailureWithLayout => write!(
                f,
                "the expected result says serialization fails, yet gives a hash, regions or addresses"
            ),
            Self::AddressCount {
                given,
                instruction_accounts,
            } => write!(
                f,
                "the expected layout gives addresses for {given} accounts, \
                 but the instruction has {instruction_accounts}"
            ),
            Self::Wire(_)
            | Self::UnknownField { .. }
            | Self::WrongWireType(_)
            | Self::Repeated(_)
            | Self::NotABool(..)
            | Self::TooLarge(..)
            | Self::NotAnAddress(..)
            | Self::PackedLength(..)
            | Self::NotText(_) => Ok(()),
        }
    }
}

impl std::error::Error for Refusal {}
