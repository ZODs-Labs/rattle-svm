//! The port through which `verify/` reads how validators serialize a program's input: a
//! [`Case`] and what it expects, as the conformance vectors of the `vm_serialization` harness
//! record it.

mod case;
#[cfg(test)]
mod fixtures;

pub use case::{
    Account, AccountAddresses, Case, Expected, Feature, InstructionAccount, Layout, Region,
};
