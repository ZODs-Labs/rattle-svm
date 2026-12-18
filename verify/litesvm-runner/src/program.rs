//! Reads back the ELF that the runtime runs for a program, and the loader that owns it.

use crate::RunError;
use litesvm::LiteSVM;
use solana_address::Address;
use solana_loader_v3_interface::state::UpgradeableLoaderState;
use solana_sdk_ids::{bpf_loader, bpf_loader_deprecated, bpf_loader_upgradeable};

pub(crate) struct DeployedCode {
    pub(crate) loader: Address,
    pub(crate) elf: Vec<u8>,
}

impl DeployedCode {
    pub(crate) fn elf_sha256(&self) -> [u8; 32] {
        solana_sha256_hasher::hash(&self.elf).to_bytes()
    }
}

/// A loader-v3 program keeps its ELF in its program data account, after that account's metadata.
pub(crate) fn code_of(svm: &LiteSVM, program: Address) -> Result<DeployedCode, RunError> {
    let account = svm
        .get_account(&program)
        .ok_or(RunError::NotDeployed { program })?;
    let loader = account.owner;
    if !account.executable {
        return Err(RunError::NotAProgram {
            program,
            owner: loader,
        });
    }
    if loader == bpf_loader::ID || loader == bpf_loader_deprecated::ID {
        return Ok(DeployedCode {
            loader,
            elf: account.data,
        });
    }
    if loader != bpf_loader_upgradeable::ID {
        return Err(RunError::NotAProgram {
            program,
            owner: loader,
        });
    }
    let (program_data, _) = Address::find_program_address(&[program.as_ref()], &loader);
    let metadata_bytes = UpgradeableLoaderState::size_of_programdata_metadata();
    let elf = svm
        .get_account(&program_data)
        .and_then(|data| data.data.get(metadata_bytes..).map(<[u8]>::to_vec));
    elf.map(|elf| DeployedCode { loader, elf })
        .ok_or(RunError::UnreadableProgram { program })
}
