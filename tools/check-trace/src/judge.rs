//! The records read together, with everything wrong with each of them.

use std::collections::{BTreeMap, BTreeSet};

use check::{CannotRun, Finding};

use crate::records::{
    DEVIATIONS_PATH, Entry, HAZARDS_PATH, NONCONFORMANCES_PATH, REQUIREMENTS_PATH, Requirement,
    read_deviations, read_hazards, read_nonconformances, read_requirements,
};

/// What check-trace reads from the repository.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// Every tracked text file's content, by path.
    pub files: BTreeMap<String, String>,
    /// Every tracked path, text or not.
    pub tracked: BTreeSet<String>,
}

impl Snapshot {
    /// Records a tracked file: its path always, and its content when it holds no NUL byte.
    pub fn add_file(&mut self, path: String, contents: &[u8]) {
        if !contents.contains(&0) {
            self.files
                .insert(path.clone(), String::from_utf8_lossy(contents).into_owned());
        }
        self.tracked.insert(path);
    }
}

/// The records and citations read, and everything wrong with them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assessment {
    /// The requirements that read.
    pub requirements: Vec<Requirement>,
    /// The hazards that read.
    pub hazards: Vec<Entry>,
    /// The nonconformances that read.
    pub nonconformances: Vec<Entry>,
    /// What is wrong.
    pub findings: Vec<Finding>,
}

/// Reads and judges the records and every citation of them.
///
/// # Errors
/// When a record file is not tracked.
pub fn assess(snapshot: &Snapshot) -> Result<Assessment, CannotRun> {
    let [requirements, hazards, nonconformances, deviations] = record_texts(snapshot)?;
    let requirements = read_requirements(requirements);
    let hazards = read_hazards(hazards);
    let nonconformances = read_nonconformances(nonconformances);
    let deviations = read_deviations(deviations);
    let findings: Vec<Finding> = [
        &requirements.findings,
        &hazards.findings,
        &nonconformances.findings,
        &deviations.findings,
    ]
    .into_iter()
    .flatten()
    .cloned()
    .collect();
    Ok(Assessment {
        requirements: requirements.rows,
        hazards: hazards.rows,
        nonconformances: nonconformances.rows,
        findings,
    })
}

fn record_texts(snapshot: &Snapshot) -> Result<[&str; 4], CannotRun> {
    let paths = [
        REQUIREMENTS_PATH,
        HAZARDS_PATH,
        NONCONFORMANCES_PATH,
        DEVIATIONS_PATH,
    ];
    let missing: Vec<&str> = paths
        .into_iter()
        .filter(|path| !snapshot.files.contains_key(*path))
        .collect();
    if !missing.is_empty() {
        return Err(CannotRun::new(
            format!(
                "the assurance records are not tracked: {}",
                missing.join(", ")
            ),
            "Add them in the formats the assurance documents use",
        ));
    }
    Ok(paths.map(|path| snapshot.files.get(path).map_or("", String::as_str)))
}

#[cfg(test)]
mod tests;
