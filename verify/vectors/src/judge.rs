//! The verdict of a conformance run (ADR-0010; `toolchain/README.md`, Conformance): `AnTT`'s report of the cases and
//! the slow kernel's recheck of their cache, held to what the reader expects of each case module and to the known
//! refusals. It reads text and decides; `toolchain/check-vectors` runs the programs around it.

mod inputs;
#[cfg(test)]
mod tests;

pub use inputs::Malformed;
use inputs::{
    Checked, Expected, LIBRARY, Report, read_expected, read_known, read_rechecked, read_report,
};
use std::collections::{BTreeMap, BTreeSet};

/// The extension of a module's checked file in `AnTT`'s cache.
const CHECKED_FILE: &str = ".oantt";
use std::fmt;

/// The four texts that a run's verdict reads.
#[derive(Debug, Clone, Copy)]
pub struct Texts<'a> {
    /// `read-vectors --declarations` of the vectors that the cases were written from.
    pub declarations: &'a str,
    /// `antt report`'s JSON of the cases.
    pub report: &'a str,
    /// `verify/vectors/known-refusals`.
    pub known: &'a str,
}

/// What the slow kernel rechecks, once the report holds: the cache less the files of the modules with a refused
/// claim, which hold them in part, and so each claim of each other module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// The claims that the recheck covers, by their whole names.
    pub claims: Vec<String>,
    /// The modules whose files the recheck leaves out.
    pub modules_in_part: Vec<String>,
}

/// Why a run fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// An input that the verdict cannot read.
    Malformed(Malformed),
    /// The checked modules are not the root and one for each vector that the reader read.
    Modules {
        /// Expected and not checked.
        missing: Vec<String>,
        /// Checked and not expected.
        unexpected: Vec<String>,
    },
    /// A module whose admitted and refused declarations are not as many as the reader counts.
    Declarations {
        /// The module.
        module: String,
        /// The reader's count.
        expected: u64,
        /// Admitted and refused, by the report.
        checked: u64,
    },
    /// A module not admitted in full: the counts that are not 0, or that it stopped early.
    NotInFull {
        /// The module.
        module: String,
        /// Each count, with its value.
        counts: Vec<String>,
    },
    /// Files of the cases that are no module, each with `AnTT`'s reason.
    NoModules(Vec<String>),
    /// Refused claims other than the known refusals, each as its vector, claim and digest.
    Refusals {
        /// Refused and not listed.
        unlisted: Vec<String>,
        /// Listed and not refused with that message.
        unmet: Vec<String>,
    },
    /// The slow kernel's last line is not `passed`: it refused an item, or one rests on an axiom, as none is allowed.
    NotPassed,
    /// The rechecked cache lacks the file of a case module that the plan covers, or holds one of a module in part.
    CacheFiles {
        /// Covered case modules with no file.
        missing: Vec<String>,
        /// Modules in part with a file.
        in_part: Vec<String>,
    },
    /// The slow kernel's line for the cache does not say that it checked each of the cache's module files, and no
    /// file less.
    NotWhole {
        /// The line, if any.
        line: Option<String>,
        /// The module files in the cache.
        files: usize,
    },
    /// The slow kernel printed no count of the items it checked.
    NoItemCount,
}

/// Judges the report (steps 5 and 6 of `check-vectors`): the modules and their declarations, the files that are no
/// module, and the refusals against the known ones. When all hold, it gives the plan of the recheck.
///
/// # Errors
/// Each way in which the report fails the run.
pub fn judge_report(texts: Texts<'_>) -> Result<Plan, Vec<Failure>> {
    let expected = read_expected(texts.declarations).map_err(malformed)?;
    let report = read_report(texts.report).map_err(malformed)?;
    let known = read_known(texts.known).map_err(malformed)?;
    let mut failures = module_failures(&expected, &report);
    if !report.no_modules.is_empty() {
        failures.push(Failure::NoModules(report.no_modules.clone()));
    }
    let refused: BTreeSet<String> = report
        .modules
        .iter()
        .flat_map(|module| {
            module.refused.iter().map(move |refused| {
                format!(
                    "{} {} {}",
                    vector_of(&module.name),
                    refused.claim,
                    refused.digest()
                )
            })
        })
        .collect();
    let listed: BTreeSet<String> = known
        .iter()
        .map(|known| format!("{} {} {}", known.vector, known.claim, known.digest))
        .collect();
    if refused != listed {
        failures.push(Failure::Refusals {
            unlisted: refused.difference(&listed).cloned().collect(),
            unmet: listed.difference(&refused).cloned().collect(),
        });
    }
    if !failures.is_empty() {
        return Err(failures);
    }
    Ok(plan(&expected, &report))
}

/// What the recheck of step 4 left: the names in the folder that the slow kernel was given as `/cache`, one a line,
/// and what its one call printed.
#[derive(Debug, Clone, Copy)]
pub struct Recheck<'a> {
    /// The names of the rechecked cache's top folder.
    pub cache_files: &'a str,
    /// `antt-core --kernel proved` over that folder, with no axiom allowed.
    pub output: &'a str,
}

/// Judges the recheck for a plan (step 4): the cache holds the file of each case module that the plan covers and
/// none of a module in part, and the slow kernel checked every module file in it, allowed no axiom, and passed. It
/// gives the number of items checked.
///
/// # Errors
/// Each way in which the recheck fails the run.
pub fn judge_recheck(
    texts: Texts<'_>,
    plan: &Plan,
    recheck: Recheck<'_>,
) -> Result<u64, Vec<Failure>> {
    let expected = read_expected(texts.declarations).map_err(malformed)?;
    let files: BTreeSet<&str> = recheck
        .cache_files
        .lines()
        .filter_map(|name| name.strip_suffix(CHECKED_FILE))
        .collect();
    let in_part: BTreeSet<&str> = plan.modules_in_part.iter().map(String::as_str).collect();
    let missing: Vec<String> = expected
        .keys()
        .filter(|module| !in_part.contains(module.as_str()) && !files.contains(module.as_str()))
        .cloned()
        .collect();
    let held_in_part: Vec<String> = in_part
        .iter()
        .filter(|module| files.contains(*module))
        .map(|module| (*module).to_owned())
        .collect();
    let mut failures = Vec::new();
    if !missing.is_empty() || !held_in_part.is_empty() {
        failures.push(Failure::CacheFiles {
            missing,
            in_part: held_in_part,
        });
    }
    let rechecked = read_rechecked(recheck.output);
    if rechecked.whole_modules != u64::try_from(files.len()).ok() {
        failures.push(Failure::NotWhole {
            line: rechecked.cache_line,
            files: files.len(),
        });
    }
    if !rechecked.passed {
        failures.push(Failure::NotPassed);
    }
    match rechecked.items {
        Some(items) if failures.is_empty() => Ok(items),
        Some(_) => Err(failures),
        None => {
            failures.push(Failure::NoItemCount);
            Err(failures)
        }
    }
}

/// What a passing run checked (step 7), with the items that the slow kernel rechecked, but for the commit, which the
/// command prints.
///
/// # Errors
/// When an input cannot be read.
pub fn summary(texts: Texts<'_>, plan: &Plan, items: u64) -> Result<String, Malformed> {
    let expected = read_expected(texts.declarations)?;
    let report = read_report(texts.report)?;
    let admitted: u64 = report.modules.iter().map(|module| module.admitted).sum();
    let not_rechecked: usize = plan
        .modules_in_part
        .iter()
        .filter_map(|module| expected.get(module))
        .map(|module| module.claims.len())
        .sum();
    let refusals: Vec<String> = report
        .modules
        .iter()
        .flat_map(|module| {
            module.refused.iter().map(move |refused| {
                format!(
                    "refused {} {}: {}\n",
                    module.name, refused.claim, refused.message
                )
            })
        })
        .collect();
    Ok(format!(
        "case modules: {}\ndeclarations admitted: {admitted}\nitems of the cache rechecked by the slow kernel, none \
         resting on an axiom: {items}\nclaims among them: {}\nclaims not rechecked, in modules with a refused claim: \
         {not_rechecked}\nclaims refused, as verify/vectors/known-refusals lists: {}\n{}",
        expected.len(),
        plan.claims.len(),
        refusals.len(),
        refusals.concat()
    ))
}

fn malformed(error: Malformed) -> Vec<Failure> {
    vec![Failure::Malformed(error)]
}

/// The vector that a case module is named for: its name less `Cases.Case_`, with `.fix`.
fn vector_of(module: &str) -> String {
    let stem = module
        .strip_prefix(LIBRARY)
        .and_then(|rest| rest.strip_prefix(".Case_"))
        .unwrap_or(module);
    format!("{stem}.fix")
}

fn module_failures(expected: &BTreeMap<String, Expected>, report: &Report) -> Vec<Failure> {
    let checked: BTreeMap<&str, &Checked> = report
        .modules
        .iter()
        .map(|module| (module.name.as_str(), module))
        .collect();
    let mut wanted: BTreeMap<&str, u64> = expected
        .iter()
        .map(|(module, expected)| (module.as_str(), expected.declarations))
        .collect();
    wanted.insert(LIBRARY, 0);
    let mut failures = Vec::new();
    let missing: Vec<String> = wanted
        .keys()
        .filter(|module| !checked.contains_key(*module))
        .map(|module| (*module).to_owned())
        .collect();
    let unexpected: Vec<String> = checked
        .keys()
        .filter(|module| !wanted.contains_key(*module))
        .map(|module| (*module).to_owned())
        .collect();
    let as_expected = missing.is_empty() && unexpected.is_empty();
    if !as_expected {
        failures.push(Failure::Modules {
            missing,
            unexpected,
        });
    }
    for (name, module) in &checked {
        if let Some(&declarations) = wanted.get(name)
            && declarations != module.admitted + module.rejected
        {
            failures.push(Failure::Declarations {
                module: module.name.clone(),
                expected: declarations,
                checked: module.admitted + module.rejected,
            });
        }
        if !module.not_in_full.is_empty() {
            failures.push(Failure::NotInFull {
                module: module.name.clone(),
                counts: module.not_in_full.clone(),
            });
        }
    }
    failures
}

fn plan(expected: &BTreeMap<String, Expected>, report: &Report) -> Plan {
    let modules_in_part: Vec<String> = report
        .modules
        .iter()
        .filter(|module| !module.refused.is_empty())
        .map(|module| module.name.clone())
        .collect();
    let claims = expected
        .iter()
        .filter(|(module, _)| !modules_in_part.contains(*module))
        .flat_map(|(module, expected)| {
            expected
                .claims
                .iter()
                .map(move |claim| format!("{module}.{claim}"))
        })
        .collect();
    Plan {
        claims,
        modules_in_part,
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(error) => write!(f, "{error}"),
            Self::Modules {
                missing,
                unexpected,
            } => write!(
                f,
                "the modules that AnTT checked are not the root and one for each vector that the reader read: \
                 not checked [{}], not expected [{}]",
                listed(missing),
                listed(unexpected)
            ),
            Self::Declarations {
                module,
                expected,
                checked,
            } => write!(
                f,
                "{module} admits or refuses {checked} declarations; seam S7 fixes {expected} for it"
            ),
            Self::NotInFull { module, counts } => {
                write!(f, "{module} is not admitted in full: {}", listed(counts))
            }
            Self::NoModules(files) => {
                write!(
                    f,
                    "the cases hold files that are no module: {}",
                    listed(files)
                )
            }
            Self::Refusals { .. }
            | Self::NotPassed
            | Self::CacheFiles { .. }
            | Self::NotWhole { .. }
            | Self::NoItemCount => self.fmt_refusals_and_recheck(f),
        }
    }
}

impl Failure {
    /// Writes the failures of the refusals and of the recheck; the others are written above.
    fn fmt_refusals_and_recheck(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refusals { unlisted, unmet } => write!(
                f,
                "the refused claims differ from verify/vectors/known-refusals: refused and not listed, each a \
                 nonconformance until the model is fixed [{}]; listed and not refused with that message [{}]",
                listed(unlisted),
                listed(unmet)
            ),
            Self::NotPassed => write!(
                f,
                "the slow kernel did not end with passed: it refused an item of the cache, or found one resting \
                 on an axiom, as it allows none"
            ),
            Self::CacheFiles { missing, in_part } => write!(
                f,
                "the rechecked cache holds no file for case modules that the recheck covers [{}], and files of \
                 modules in part [{}]",
                listed(missing),
                listed(in_part)
            ),
            Self::NotWhole { line, files } => write!(
                f,
                "the slow kernel does not say that it checked each of the cache's {files} module files and left \
                 none: its line for /cache is {}",
                line.as_deref().unwrap_or("missing")
            ),
            Self::NoItemCount => write!(
                f,
                "the slow kernel printed no count of the items it checked"
            ),
            Self::Malformed(_)
            | Self::Modules { .. }
            | Self::Declarations { .. }
            | Self::NotInFull { .. }
            | Self::NoModules(_) => Ok(()),
        }
    }
}

fn listed(items: &[String]) -> String {
    items.join(", ")
}
