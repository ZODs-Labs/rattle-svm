//! The pinned Rattle checkout as the toolchain's container mounts it, and the parts of it that a row
//! of the dependency table in `docs/ARCHITECTURE.md` may name.
//!
//! Rattle's logic, MIR and core are written in `AnTT` and mount its library, so each of those parts
//! holds the library as well: the rows of `spec/` and `theory/`, which name `Rattle logic`, need not
//! name `Rattle AnTT library` too.
//!
//! The container mounts the patched copy of Rattle at the same place when a run asks for it
//! (ADR-0012). The copy adds `rattle/logic/solana/`, Solana's libraries, which the patched logic
//! reads beside Linux's, so `Rattle logic` holds them, as it holds every folder of `rattle/logic/`.
//! The pinned checkout has no such folder, so a project that mounts one is checked on the copy.
//!
//! The two bootstrap parts hold exactly the library folders that their project files mount from the
//! checkout, and nothing below them, where other libraries lie, such as `logic/guarantees/tests`.
//! Both files also mount `rattle/build/mounts/`, through which the proof reaches the Linux, x86 and
//! runtime-theory proofs that `rattle/bootstrap/mounts/sources` lists, and projects they reach read
//! the x86 model and Linux's call table from `rattle/build/`, all of which
//! `rattle/bootstrap/mounts/generate.sh` writes. No part holds `rattle/build/` yet: the pinned
//! checkout never has it, since Rattle ignores it and `toolchain/check-rattle` refuses an ignored
//! file, and only the patched copy, where `toolchain/copy-rattle` runs the generator, has it. A part
//! gains those folders with the first project of ours that mounts one.

/// Where the toolchain's container mounts the pinned Rattle checkout, or the patched copy of it
/// (`toolchain/README.md`).
const CHECKOUT: &str = "/rattle/";

/// The library of `AnTT` itself, in the checkout. Every part is written on it: Rattle's own project
/// files mount it, as `rattle/logic/guarantees/antt-project.json` does. Where they write
/// `rattle/antt/lib`, that is a link to this folder.
const ANTT_LIBRARY: &str = "/rattle/antt/lib/";

/// A part of Rattle, which a row of the dependency table names as `Rattle <part>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    /// The semantics of MIR and the program logic, as `AnTT` libraries.
    Logic,
    /// The semantics of MIR, and the compiler's crate that defines it.
    Mir,
    /// The `core` library of the language.
    Core,
    /// The library of `AnTT` itself, and nothing more.
    AnttLibrary,
    /// The small backend, in `AnTT`, that compiles MIR to an x86-64 Linux executable.
    BootstrapBackend,
    /// The proof of the bootstrap backend, with the libraries it mounts from the checkout.
    BootstrapProof,
}

impl Part {
    /// Every part.
    pub const ALL: [Self; 6] = [
        Self::Logic,
        Self::Mir,
        Self::Core,
        Self::AnttLibrary,
        Self::BootstrapBackend,
        Self::BootstrapProof,
    ];

    /// The part a row names by `name`, the words after `Rattle `.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.name() == name)
    }

    /// The words after `Rattle ` that name the part on a row.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Logic => "logic",
            Self::Mir => "MIR",
            Self::Core => "core",
            Self::AnttLibrary => "AnTT library",
            Self::BootstrapBackend => "bootstrap backend",
            Self::BootstrapProof => "bootstrap proof",
        }
    }

    /// The folders of the checkout, as the container mounts it, that the part is made of. The
    /// folders of the first four are those of Rattle's `rattle/README.md` and
    /// `rattle/logic/README.md`; those of the bootstrap parts are the libraries their project files
    /// mount.
    #[must_use]
    pub const fn folders(self) -> &'static [&'static str] {
        match self {
            Self::Logic => &["/rattle/rattle/logic/", ANTT_LIBRARY],
            Self::Mir => &[
                "/rattle/rattle/logic/semantics/",
                "/rattle/rattle/compiler/mir/",
                ANTT_LIBRARY,
            ],
            Self::Core => &["/rattle/rattle/library/core/", ANTT_LIBRARY],
            Self::AnttLibrary => &[ANTT_LIBRARY],
            Self::BootstrapBackend => BOOTSTRAP_BACKEND,
            Self::BootstrapProof => BOOTSTRAP_PROOF,
        }
    }

    /// Whether `path`, an absolute path as a project file writes it, is one of the part's folders,
    /// or lies below one of a part other than the two bootstrap ones.
    #[must_use]
    pub fn holds(self, path: &str) -> bool {
        let folder = format!("{}/", path.trim_end_matches('/'));
        let folders = self.folders();
        is_in_checkout(path)
            && match self {
                Self::BootstrapBackend | Self::BootstrapProof => folders.contains(&folder.as_str()),
                Self::Logic | Self::Mir | Self::Core | Self::AnttLibrary => {
                    folders.iter().any(|part| folder.starts_with(part))
                }
            }
    }
}

/// Whether `path`, an absolute path as a project file writes it, lies in the checkout. A path with
/// a `..` could climb out of it, so it never does.
#[must_use]
pub fn is_in_checkout(path: &str) -> bool {
    path.starts_with(CHECKOUT) && !path.split('/').any(|part| part == "..")
}

/// The bootstrap backend, and the libraries that `rattle/bootstrap/backend/antt-project.json` mounts
/// from the checkout.
const BOOTSTRAP_BACKEND: &[&str] = &[
    "/rattle/rattle/bootstrap/backend/",
    "/rattle/rattle/compiler/backend/refinement/behavior/",
    "/rattle/rattle/compiler/lemmas/",
    "/rattle/rattle/logic/guarantees/",
    "/rattle/rattle/logic/linux/calls/",
    "/rattle/rattle/logic/semantics/denotation/",
    "/rattle/rattle/logic/semantics/ieee/",
    "/rattle/rattle/logic/semantics/integers/",
    "/rattle/rattle/logic/semantics/language/",
    "/rattle/rattle/logic/semantics/machine/",
    ANTT_LIBRARY,
    "/rattle/antt/lib/native/",
];

/// The bootstrap proof, and the libraries that `rattle/bootstrap/proof/antt-project.json` mounts
/// from the checkout: the backend, the x86 model in `compiler/backend/refinement/model/source/`,
/// Linux's platform model in `logic/linux/`, and the threads proof among them.
const BOOTSTRAP_PROOF: &[&str] = &[
    "/rattle/rattle/bootstrap/proof/",
    "/rattle/rattle/bootstrap/backend/",
    "/rattle/rattle/compiler/backend/abi/tables/model/",
    "/rattle/rattle/compiler/backend/refinement/behavior/",
    "/rattle/rattle/compiler/backend/refinement/function/",
    "/rattle/rattle/compiler/backend/refinement/instances/",
    "/rattle/rattle/compiler/backend/refinement/model/source/x86/",
    "/rattle/rattle/compiler/backend/refinement/model/source/x86-user/",
    "/rattle/rattle/compiler/backend/refinement/threads/",
    "/rattle/rattle/compiler/base/lists/",
    "/rattle/rattle/compiler/lemmas/",
    "/rattle/rattle/logic/guarantees/",
    "/rattle/rattle/logic/linux/calls/",
    "/rattle/rattle/logic/linux/inputs/",
    "/rattle/rattle/logic/semantics/denotation/",
    "/rattle/rattle/logic/semantics/ieee/",
    "/rattle/rattle/logic/semantics/integers/",
    "/rattle/rattle/logic/semantics/language/",
    "/rattle/rattle/logic/semantics/machine/",
    "/rattle/rattle/logic/semantics/memory/",
    "/rattle/rattle/logic/semantics/trees/",
    "/rattle/rattle/logic/sep/",
    ANTT_LIBRARY,
    "/rattle/antt/lib/native/",
];

#[cfg(test)]
mod tests;
