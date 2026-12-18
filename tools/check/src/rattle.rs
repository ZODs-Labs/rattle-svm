//! The pinned Rattle checkout as the toolchain's container mounts it, and the parts of it that a row
//! of the dependency table in `docs/ARCHITECTURE.md` may name.

/// Where the toolchain's container mounts the pinned Rattle checkout (`toolchain/README.md`).
const CHECKOUT: &str = "/rattle/";

/// The library of `AnTT` itself, in the checkout. Every part is written on it: Rattle's own project
/// files mount it, as `rattle/logic/guarantees/antt-project.json` does.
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
}

impl Part {
    /// Every part.
    pub const ALL: [Self; 4] = [Self::Logic, Self::Mir, Self::Core, Self::AnttLibrary];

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
        }
    }

    /// The folders of the checkout, as the container mounts it, that the part is made of. The
    /// folders are those of Rattle's `rattle/README.md` and `rattle/logic/README.md`.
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
        }
    }

    /// Whether `path`, an absolute path as a project file writes it, is one of the part's folders
    /// or lies below one.
    #[must_use]
    pub fn holds(self, path: &str) -> bool {
        let folder = format!("{}/", path.trim_end_matches('/'));
        is_in_checkout(path) && self.folders().iter().any(|part| folder.starts_with(part))
    }
}

/// Whether `path`, an absolute path as a project file writes it, lies in the checkout. A path with
/// a `..` could climb out of it, so it never does.
#[must_use]
pub fn is_in_checkout(path: &str) -> bool {
    path.starts_with(CHECKOUT) && !path.split('/').any(|part| part == "..")
}

#[cfg(test)]
mod tests;
