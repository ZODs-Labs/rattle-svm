//! The four texts that a conformance run's verdict reads, each read once into what the verdict needs: the reader's
//! list of each case module's declarations, `AnTT`'s report of the cases, the known refusals, and the slow kernel's
//! lines.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt;

/// The library that the cases' project file names (`docs/seams/cases.md`).
pub(crate) const LIBRARY: &str = "Cases";
/// The counts of a module's report that are 0 when the module is admitted in full: an axiom and an error outside
/// any declaration are counted in neither `admitted` nor `not_admitted` (Rattle's `antt/docs/tooling.md`, line 350).
pub(crate) const NOT_IN_FULL: [&str; 5] = [
    "with_holes",
    "axioms",
    "undetermined",
    "errors_outside",
    "admitted_by_signature",
];

/// An input that is not what the verdict can read: which, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Malformed {
    input: &'static str,
    reason: String,
}

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.input, self.reason)
    }
}

impl std::error::Error for Malformed {}

/// What the reader expects of one case module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Expected {
    pub(crate) declarations: u64,
    pub(crate) claims: Vec<String>,
}

/// Reads `read-vectors --declarations`: a line for each case module, its name, its count and its claims.
pub(crate) fn read_expected(text: &str) -> Result<BTreeMap<String, Expected>, Malformed> {
    let malformed = |reason: String| Malformed {
        input: "the reader's list of declarations",
        reason,
    };
    let mut modules = BTreeMap::new();
    for line in text.lines() {
        let mut words = line.split(' ');
        let (Some(module), Some(Ok(declarations))) = (words.next(), words.next().map(str::parse))
        else {
            return Err(malformed(format!(
                "has the line {line:?}, not a module and a count"
            )));
        };
        let expected = Expected {
            declarations,
            claims: words.map(str::to_owned).collect(),
        };
        if modules
            .insert(format!("{LIBRARY}.{module}"), expected)
            .is_some()
        {
            return Err(malformed(format!("names {module} twice")));
        }
    }
    Ok(modules)
}

/// One module of the cases, as `AnTT`'s report gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Checked {
    pub(crate) name: String,
    pub(crate) admitted: u64,
    pub(crate) rejected: u64,
    /// Each count of [`NOT_IN_FULL`] that is not 0, and whether the module stopped early.
    pub(crate) not_in_full: Vec<String>,
    pub(crate) refused: Vec<Refused>,
}

/// A declaration that `AnTT` refused, with its errors' messages joined by line feeds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Refused {
    pub(crate) claim: String,
    pub(crate) message: String,
}

impl Refused {
    /// The SHA-256, in lowercase hex, of the message, as `verify/vectors/known-refusals` records it.
    pub(crate) fn digest(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut hex = String::with_capacity(64);
        for byte in Sha256::digest(self.message.as_bytes()) {
            hex.push(char::from(HEX[usize::from(byte >> 4)]));
            hex.push(char::from(HEX[usize::from(byte & 0xf)]));
        }
        hex
    }
}

/// `AnTT`'s report of the cases: the modules of [`LIBRARY`], and each file of it that is no module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) modules: Vec<Checked>,
    pub(crate) no_modules: Vec<String>,
}

/// Reads `antt report`'s JSON (Rattle's `antt/docs/tooling.md`, lines 121 and 347 to 356).
pub(crate) fn read_report(text: &str) -> Result<Report, Malformed> {
    let root: Value = serde_json::from_str(text)
        .map_err(|error| report_error(format!("is not JSON: {error}")))?;
    let mut modules = Vec::new();
    for module in list(&root, "modules")? {
        if module.get("library").and_then(Value::as_str) == Some(LIBRARY) {
            modules.push(checked(module)?);
        }
    }
    let library = list(&root, "libraries")?
        .iter()
        .find(|library| library.get("name").and_then(Value::as_str) == Some(LIBRARY))
        .ok_or_else(|| report_error(format!("names no library {LIBRARY}")))?;
    let mut no_modules = Vec::new();
    for file in list(library, "files_that_are_no_modules")? {
        no_modules.push(format!(
            "{}: {}",
            text_at(file, "file")?,
            text_at(file, "why")?
        ));
    }
    let in_all = number(field(&root, "sums")?, "files_that_are_no_modules")?;
    if no_modules.is_empty() && in_all > 0 {
        no_modules.push(format!("{in_all} in all"));
    }
    Ok(Report {
        modules,
        no_modules,
    })
}

fn checked(module: &Value) -> Result<Checked, Malformed> {
    let counts = field(module, "counts")?;
    let mut not_in_full = Vec::new();
    for name in NOT_IN_FULL {
        let count = number(counts, name)?;
        if count != 0 {
            not_in_full.push(format!("{name} {count}"));
        }
    }
    if module
        .get("stopped")
        .is_some_and(|stopped| !stopped.is_null())
    {
        not_in_full.push("stopped early".to_owned());
    }
    let mut refused = Vec::new();
    for report in list(module, "declaration_reports")? {
        if report.get("status").and_then(Value::as_str) == Some("rejected") {
            let mut messages = Vec::new();
            for error in list(report, "errors")? {
                messages.push(text_at(error, "message")?);
            }
            refused.push(Refused {
                claim: text_at(report, "name")?.to_owned(),
                message: messages.join("\n"),
            });
        }
    }
    Ok(Checked {
        name: text_at(module, "name")?.to_owned(),
        admitted: number(counts, "admitted")?,
        rejected: number(counts, "rejected")?,
        not_in_full,
        refused,
    })
}

fn report_error(reason: String) -> Malformed {
    Malformed {
        input: "AnTT's report",
        reason,
    }
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value, Malformed> {
    value
        .get(key)
        .ok_or_else(|| report_error(format!("has no {key} where it is needed")))
}

fn list<'a>(value: &'a Value, key: &str) -> Result<&'a Vec<Value>, Malformed> {
    field(value, key)?
        .as_array()
        .ok_or_else(|| report_error(format!("gives {key} as no list")))
}

fn text_at<'a>(value: &'a Value, key: &str) -> Result<&'a str, Malformed> {
    field(value, key)?
        .as_str()
        .ok_or_else(|| report_error(format!("gives {key} as no text")))
}

fn number(value: &Value, key: &str) -> Result<u64, Malformed> {
    field(value, key)?
        .as_u64()
        .ok_or_else(|| report_error(format!("gives {key} as no count")))
}

/// A line of `verify/vectors/known-refusals`: a vector, a claim and the digest of `AnTT`'s message, with the
/// nonconformance that the line records.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Known {
    pub(crate) vector: String,
    pub(crate) claim: String,
    pub(crate) digest: String,
}

/// Reads the known refusals: one line each, of a vector, a claim, a SHA-256 and a nonconformance's ID.
pub(crate) fn read_known(text: &str) -> Result<Vec<Known>, Malformed> {
    let mut known = Vec::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let [vector, claim, digest, nonconformance] = words.as_slice() else {
            return Err(known_error(line));
        };
        let is_name = |word: &str, more: fn(u8) -> bool| {
            !word.is_empty() && word.bytes().all(|byte| more(byte) || byte == b'_')
        };
        let well_formed = vector
            .strip_suffix(".fix")
            .is_some_and(|stem| is_name(stem, |byte| byte.is_ascii_alphanumeric()))
            && is_name(claim, |byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit()
            })
            && digest.len() == 64
            && digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            && nonconformance.strip_prefix("NC-").is_some_and(|number| {
                !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
            });
        if !well_formed {
            return Err(known_error(line));
        }
        known.push(Known {
            vector: (*vector).to_owned(),
            claim: (*claim).to_owned(),
            digest: (*digest).to_owned(),
        });
    }
    Ok(known)
}

fn known_error(line: &str) -> Malformed {
    Malformed {
        input: "verify/vectors/known-refusals",
        reason: format!(
            "has the line {line:?}, not a vector, a claim, a SHA-256 in lowercase hex and a nonconformance's ID"
        ),
    }
}

/// What one call of the slow kernel printed: for each shown claim, the axioms that its line says it rests on, and
/// whether its last line is `passed`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rechecked {
    pub(crate) rested_on: Vec<(String, String)>,
    pub(crate) passed: bool,
}

/// Reads the lines that `antt-core --hashes --show` prints for each claim: the statement's hash, which names the
/// claim, then `-- it rests on …; axioms: …` (Rattle's `antt/crates/antt-core/src/shown.rs`, line 224).
pub(crate) fn read_rechecked(text: &str) -> Rechecked {
    let mut rested_on = Vec::new();
    let mut claim = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("-- content hash of the statement of \"") {
            claim = rest.split_once("\": ").map(|(name, _)| name.to_owned());
        } else if let (Some(name), true) = (&claim, line.starts_with("-- it rests on ")) {
            let axioms = line
                .rsplit_once("; axioms: ")
                .map_or("", |(_, axioms)| axioms);
            rested_on.push((name.clone(), axioms.to_owned()));
            claim = None;
        }
    }
    let passed = text.lines().rev().find(|line| !line.is_empty()) == Some("passed");
    Rechecked { rested_on, passed }
}
