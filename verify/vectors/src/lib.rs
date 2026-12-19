//! The port through which `verify/` reads how validators serialize a program's input: a
//! [`Case`] and what it expects, read from the conformance vectors of the `vm_serialization`
//! harness, or a [`Refusal`] that says why a vector was not read. Protobuf stays behind it.

mod case;
mod counts;
mod decode;
#[cfg(test)]
mod fixtures;
mod folder;
mod rebuild;
mod refusal;
mod wire;
mod xxh64;

pub use case::{
    Account, AccountAddresses, Case, Expected, Feature, InstructionAccount, Layout, Region,
};
pub use counts::Tally;
pub use decode::{ENTRY_POINT, read_case};
pub use folder::{Entry, EntryRefusal, FolderError, Vector, read_folder};
pub use rebuild::{NotRebuilt, Rules, agrees};
pub use refusal::{Place, Refusal};
pub use wire::WireError;
