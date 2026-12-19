//! The programs of the suite, each stated by a spec in `verify/bench/specs/`.

use solana_address::Address;

/// The key every program is deployed at, so that a case can name it as an account's owner
/// (`verify/bench/specs/README.md`).
pub const PROGRAM_KEY: Address = Address::new_from_array([0x0b; 32]);

/// A program of the suite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Program {
    /// Returns success, reading nothing.
    Noop,
    /// Logs a fixed string.
    Log,
    /// Compares an account's key with its owner.
    CompareKeys,
    /// Adds one to a count in an account the program owns.
    Counter,
    /// Moves lamports from one account to another.
    TransferLamports,
}

/// A group of the suite: the programs of ADR-0018's details, grouped by how much they do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// One small operation.
    Micro,
    /// A program with accounts, checks and effects.
    Core,
}

impl Program {
    /// Every program of the suite, in the order of the suite's table.
    pub const ALL: [Self; 5] = [
        Self::Noop,
        Self::Log,
        Self::CompareKeys,
        Self::Counter,
        Self::TransferLamports,
    ];

    /// The program's name: its spec is `<name>.md` and its benchmark cases are in `<name>/`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Noop => "noop",
            Self::Log => "log",
            Self::CompareKeys => "compare-keys",
            Self::Counter => "counter",
            Self::TransferLamports => "transfer-lamports",
        }
    }

    /// The program's group.
    #[must_use]
    pub const fn group(self) -> Group {
        match self {
            Self::Noop | Self::Log | Self::CompareKeys => Group::Micro,
            Self::Counter | Self::TransferLamports => Group::Core,
        }
    }
}

impl Group {
    /// The group's name, as the specs write it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Micro => "micro",
            Self::Core => "core",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Verifies RQ-VER-068.
    #[test]
    fn has_a_spec_and_a_folder_of_cases_for_every_program() {
        let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("specs");
        for program in Program::ALL {
            assert!(specs.join(format!("{}.md", program.name())).is_file());
            assert!(specs.join(program.name()).is_dir());
        }
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn writes_the_program_key_as_the_specs_name_it() {
        assert_eq!(
            PROGRAM_KEY.to_string(),
            "k7FaK87WHGVXzkaoHb7CdVPgkKDQhZ29VLDeBVbDfYn"
        );
    }
}
