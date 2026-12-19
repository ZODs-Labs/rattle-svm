//! The port through which `verify/` reads how validators serialize a program's input: a
//! [`Case`] and what it expects, read from the conformance vectors of the `vm_serialization`
//! harness, or a [`Refusal`] that says why a vector was not read. Protobuf stays behind it. A read
//! vector can be written as a case, in the `AnTT` text of seam S7 (`docs/seams/cases.md`), and a
//! conformance run over the cases is judged here.

mod case;
mod case_module;
mod counts;
mod declarations;
mod decode;
#[cfg(test)]
mod fixtures;
mod folder;
mod judge;
mod rebuild;
mod refusal;
mod wire;
mod xxh64;

pub use case::{
    Account, AccountAddresses, Case, Expected, Feature, InstructionAccount, Layout, Region,
};
pub use case_module::{PROJECT_FILE, case_module, module_name, root_module};
pub use counts::Tally;
pub use declarations::{CaseDeclarations, case_declarations};
pub use decode::{ENTRY_POINT, read_case};
pub use folder::{Entry, EntryRefusal, FolderError, Vector, read_folder};
pub use judge::{Failure, Malformed, Plan, Recheck, Texts, judge_recheck, judge_report, summary};
pub use rebuild::{NotRebuilt, Rules, agrees};
pub use refusal::{Place, Refusal};
pub use wire::WireError;
