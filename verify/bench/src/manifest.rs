//! The manifest `verify/bench/build` writes beside an entrant's programs: which entrant, from which
//! commit and tree, built with which toolchain, and the SHA-256 of each `.so`. It ties each built
//! program to the code it came from.

use crate::entrant::Entrant;
use crate::record::Pin;
use std::fmt;

/// A manifest, read and checked for form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// The entrant built.
    pub entrant: String,
    /// The line of `verify/bench/pins` its code was fetched by.
    pub source: String,
    /// The commit built.
    pub commit: String,
    /// The tree hash of the checkout built.
    pub tree_sha256: String,
    /// The toolchain, as the build describes it.
    pub toolchain: String,
    /// Each `.so` built, its file name and its SHA-256 in hex.
    pub programs: Vec<(String, String)>,
}

/// Why a manifest is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestError {
    /// A line is not a key, a space and a value, or its key is unknown.
    Malformed {
        /// The line, counted from 1.
        line: usize,
    },
    /// A key that must appear once is missing or repeated.
    NotOnce {
        /// The key.
        key: &'static str,
    },
    /// The manifest is another entrant's, or was built from other code than the pins name.
    Other {
        /// What differs.
        field: &'static str,
        /// The manifest's value.
        built: String,
        /// The value it must have.
        wanted: String,
    },
    /// The manifest lists no `.so` of that name.
    NoProgram(String),
    /// A `.so` is not the file the build wrote.
    ChangedProgram {
        /// The file.
        file: String,
        /// The SHA-256 the manifest gives.
        built: String,
        /// The SHA-256 of the file now.
        now: String,
    },
}

const ONCE: [&str; 5] = ["entrant", "source", "commit", "tree", "toolchain"];

/// Reads a manifest: lines `entrant`, `source`, `commit`, `tree` and `toolchain` once each, and a line
/// `so <file> <sha256>` for each program built.
///
/// # Errors
/// [`ManifestError`] naming the line or key that is wrong.
pub fn read_manifest(text: &str) -> Result<Manifest, ManifestError> {
    let mut once: Vec<(&str, String)> = Vec::new();
    let mut programs = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let malformed = ManifestError::Malformed { line: index + 1 };
        let (key, value) = line.split_once(' ').ok_or_else(|| malformed.clone())?;
        if key == "so" {
            let (file, sha256) = value.split_once(' ').ok_or_else(|| malformed.clone())?;
            programs.push((file.to_owned(), sha256.to_owned()));
        } else if ONCE.contains(&key) {
            once.push((key, value.to_owned()));
        } else {
            return Err(malformed);
        }
    }
    let field = |key: &'static str| {
        let mut values = once.iter().filter(|(name, _)| *name == key);
        match (values.next(), values.next()) {
            (Some((_, value)), None) => Ok(value.clone()),
            _ => Err(ManifestError::NotOnce { key }),
        }
    };
    Ok(Manifest {
        entrant: field("entrant")?,
        source: field("source")?,
        commit: field("commit")?,
        tree_sha256: field("tree")?,
        toolchain: field("toolchain")?,
        programs,
    })
}

impl Manifest {
    /// Whether this is `entrant`'s manifest, built from the code that `pin` names.
    ///
    /// # Errors
    /// [`ManifestError::Other`] naming the first field that differs.
    pub fn check_source(&self, entrant: &Entrant, pin: &Pin) -> Result<(), ManifestError> {
        let fields = [
            ("entrant", &self.entrant, entrant.name),
            ("source", &self.source, entrant.source),
            ("commit", &self.commit, pin.commit.as_str()),
            ("tree", &self.tree_sha256, pin.tree_sha256.as_str()),
        ];
        match fields
            .into_iter()
            .find(|(_, built, wanted)| built.as_str() != *wanted)
        {
            Some((field, built, wanted)) => Err(ManifestError::Other {
                field,
                built: built.clone(),
                wanted: wanted.to_owned(),
            }),
            None => Ok(()),
        }
    }

    /// Whether `elf` is the file `file` that the build wrote.
    ///
    /// # Errors
    /// [`ManifestError`] when the manifest lists no such file, or its SHA-256 differs.
    pub fn check_program(&self, file: &str, elf: &[u8]) -> Result<(), ManifestError> {
        let built = self
            .programs
            .iter()
            .find(|(name, _)| name == file)
            .map(|(_, sha256)| sha256)
            .ok_or_else(|| ManifestError::NoProgram(file.to_owned()))?;
        let now = runner::bytes_text(&solana_sha256_hasher::hash(elf).to_bytes());
        if *built == now {
            Ok(())
        } else {
            Err(ManifestError::ChangedProgram {
                file: file.to_owned(),
                built: built.clone(),
                now,
            })
        }
    }
}

impl fmt::Display for ManifestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed { line } => {
                write!(
                    formatter,
                    "line {line} of the manifest is not a known key and its value"
                )
            }
            Self::NotOnce { key } => write!(formatter, "the manifest needs one line {key}"),
            Self::Other {
                field,
                built,
                wanted,
            } => write!(
                formatter,
                "the manifest's {field} is {built}, not {wanted}: run verify/bench/build again"
            ),
            Self::NoProgram(file) => write!(formatter, "the manifest lists no {file}"),
            Self::ChangedProgram { file, built, now } => write!(
                formatter,
                "{file} has SHA-256 {now}, but the build wrote {built}: run verify/bench/build again"
            ),
        }
    }
}

impl std::error::Error for ManifestError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrant::ENTRANTS;

    const NOOP_SHA256: &str = "2d3f2b1a7d3b4f1bc4d0f3c64f2d3c6c1f4b2b0a3e3b8a0e4f6d7c8b9a0e1f20";

    fn pin() -> Pin {
        Pin {
            name: "lean-svm".to_owned(),
            url: "https://example.invalid/lean-svm.git".to_owned(),
            commit: "c".repeat(40),
            tree_sha256: "a".repeat(64),
        }
    }

    fn text(commit: &str) -> String {
        format!(
            "entrant lean-svm-rust\nsource lean-svm\ncommit {commit}\ntree {}\n\
             toolchain platform-tools v1.58\nso noop.so {NOOP_SHA256}\n",
            "a".repeat(64)
        )
    }

    /// Verifies RQ-VER-069.
    #[test]
    fn reads_a_manifest_and_accepts_the_pinned_source() {
        let manifest = read_manifest(&text(&"c".repeat(40))).unwrap();
        assert_eq!(manifest.toolchain, "platform-tools v1.58");
        assert_eq!(
            manifest.programs,
            [("noop.so".to_owned(), NOOP_SHA256.to_owned())]
        );
        assert_eq!(manifest.check_source(&ENTRANTS[3], &pin()), Ok(()));
    }

    /// Verifies RQ-VER-069.
    #[test]
    fn refuses_a_build_of_another_commit_or_entrant() {
        let manifest = read_manifest(&text(&"d".repeat(40))).unwrap();
        assert!(matches!(
            manifest.check_source(&ENTRANTS[3], &pin()),
            Err(ManifestError::Other {
                field: "commit",
                ..
            })
        ));
        let manifest = read_manifest(&text(&"c".repeat(40))).unwrap();
        assert!(matches!(
            manifest.check_source(&ENTRANTS[2], &pin()),
            Err(ManifestError::Other {
                field: "entrant",
                ..
            })
        ));
    }

    /// Verifies RQ-VER-069.
    #[test]
    fn refuses_a_program_changed_or_missing_since_the_build() {
        let manifest = read_manifest(&text(&"c".repeat(40))).unwrap();
        assert!(matches!(
            manifest.check_program("noop.so", b"another elf"),
            Err(ManifestError::ChangedProgram { .. })
        ));
        assert_eq!(
            manifest.check_program("counter.so", b""),
            Err(ManifestError::NoProgram("counter.so".to_owned()))
        );
        let empty_sha256 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let built = text(&"c".repeat(40)).replace(NOOP_SHA256, empty_sha256);
        assert_eq!(
            read_manifest(&built).unwrap().check_program("noop.so", b""),
            Ok(())
        );
    }

    /// Verifies RQ-VER-069.
    #[test]
    fn refuses_a_manifest_with_a_key_missing_repeated_or_unknown() {
        let missing = text(&"c".repeat(40)).replace("toolchain platform-tools v1.58\n", "");
        assert_eq!(
            read_manifest(&missing),
            Err(ManifestError::NotOnce { key: "toolchain" })
        );
        let repeated = format!("{}source lean-svm\n", text(&"c".repeat(40)));
        assert_eq!(
            read_manifest(&repeated),
            Err(ManifestError::NotOnce { key: "source" })
        );
        assert_eq!(
            read_manifest("built yesterday\n"),
            Err(ManifestError::Malformed { line: 1 })
        );
        assert_eq!(
            read_manifest("so noop.so\n"),
            Err(ManifestError::Malformed { line: 1 })
        );
    }
}
