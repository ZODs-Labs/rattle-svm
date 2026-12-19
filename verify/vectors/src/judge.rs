//! The verdict of a conformance run (ADR-0010; `toolchain/README.md`, Conformance): `AnTT`'s report of the cases and
//! the slow kernel's lines, held to what the reader expects of each case module and to the known refusals. It reads
//! text and decides; `toolchain/check-vectors` runs the programs around it.

mod inputs;
#[cfg(test)]
mod tests;

pub use inputs::Malformed;
use inputs::{
    Checked, Expected, LIBRARY, Report, read_expected, read_known, read_rechecked, read_report,
};
use std::collections::{BTreeMap, BTreeSet};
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

/// What the slow kernel is to recheck, once the report holds: each claim of each module with no refused claim, and
/// the modules with one, whose files in the cache hold them in part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// The claims to show, by their whole names.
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
    /// A call of the slow kernel whose last line is not `passed`, counted from 1.
    NotPassed(usize),
    /// Claims of the plan with no line, or more than one, or lines for claims outside it.
    ClaimLines {
        /// Planned claims with no line.
        missing: Vec<String>,
        /// Claims with more than one line.
        repeated: Vec<String>,
        /// Lines for claims outside the plan.
        unexpected: Vec<String>,
    },
    /// Claims that rest on axioms, each with the axioms its line names.
    RestOnAxioms(Vec<String>),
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

/// Judges the slow kernel's lines for a plan (step 4): every call passed, every planned claim has one line, and no
/// line names an axiom.
///
/// # Errors
/// Each way in which the recheck fails the run.
pub fn judge_recheck(plan: &Plan, outputs: &[String]) -> Result<(), Vec<Failure>> {
    let mut failures = Vec::new();
    let mut lines: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (call, output) in outputs.iter().enumerate() {
        let rechecked = read_rechecked(output);
        if !rechecked.passed {
            failures.push(Failure::NotPassed(call + 1));
        }
        for (claim, axioms) in rechecked.rested_on {
            lines.entry(claim).or_default().push(axioms);
        }
    }
    let planned: BTreeSet<&String> = plan.claims.iter().collect();
    let missing: Vec<String> = plan
        .claims
        .iter()
        .filter(|claim| !lines.contains_key(*claim))
        .cloned()
        .collect();
    let repeated: Vec<String> = lines
        .iter()
        .filter(|(_, axioms)| axioms.len() > 1)
        .map(|(claim, _)| claim.clone())
        .collect();
    let unexpected: Vec<String> = lines
        .keys()
        .filter(|claim| !planned.contains(claim))
        .cloned()
        .collect();
    let every_claim_once = missing.is_empty() && repeated.is_empty() && unexpected.is_empty();
    if !every_claim_once {
        failures.push(Failure::ClaimLines {
            missing,
            repeated,
            unexpected,
        });
    }
    let on_axioms: Vec<String> = lines
        .iter()
        .flat_map(|(claim, axioms)| axioms.iter().map(move |axioms| (claim, axioms)))
        .filter(|(_, axioms)| axioms.as_str() != "none")
        .map(|(claim, axioms)| format!("{claim}: {axioms}"))
        .collect();
    if !on_axioms.is_empty() {
        failures.push(Failure::RestOnAxioms(on_axioms));
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}

/// What a passing run checked (step 7), but for the commit, which the command prints.
///
/// # Errors
/// When an input cannot be read.
pub fn summary(texts: Texts<'_>, plan: &Plan) -> Result<String, Malformed> {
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
        "case modules: {}\ndeclarations admitted: {admitted}\nclaims rechecked by the slow kernel, none resting \
         on an axiom: {}\nclaims not rechecked, in modules with a refused claim: {not_rechecked}\nclaims refused, \
         as verify/vectors/known-refusals lists: {}\n{}",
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
            | Self::NotPassed(_)
            | Self::ClaimLines { .. }
            | Self::RestOnAxioms(_) => self.fmt_refusals_and_recheck(f),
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
            Self::NotPassed(call) => write!(
                f,
                "call {call} of the slow kernel did not end with passed: it refused something beside the \
                 allowed axioms"
            ),
            Self::ClaimLines {
                missing,
                repeated,
                unexpected,
            } => write!(
                f,
                "the slow kernel's lines do not give each planned claim one line: none for [{}], more than \
                 one for [{}], unplanned [{}]",
                listed(missing),
                listed(repeated),
                listed(unexpected)
            ),
            Self::RestOnAxioms(claims) => write!(
                f,
                "claims rest on axioms, by the slow kernel's lines: {}",
                listed(claims)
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
