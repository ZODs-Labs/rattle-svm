//! The records judged together: unique IDs, no cycle of parents, and every citation pointing at
//! something that exists.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use check::git::{Change, Commit, CommitId};
use check::ids::{Id, IdKind, parse_list};
use check::message::{Message, TrailerKey};
use check::paths::has_extension;
use check::{CannotRun, Finding, LineNumber, Location};

use crate::citations::{Citation, read_citations};
use crate::crates::reached_rust_files;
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
    /// The commits after the base, oldest first.
    pub commits: Vec<TracedCommit>,
}

/// A commit after the base, as the trace reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TracedCommit {
    /// Its hash.
    pub id: CommitId,
    /// Its message.
    pub message: String,
    /// Whether the trace file is the only file it changes.
    pub changes_only_the_trace: bool,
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

impl TracedCommit {
    /// A commit as the trace reads it, given the files it changes. A commit that changes only the
    /// trace is left out of it, so that regenerating right after it gives the same bytes.
    #[must_use]
    pub fn new(commit: Commit, changes: &[Change]) -> Self {
        let changes_only_the_trace = !changes.is_empty()
            && changes
                .iter()
                .all(|change| change.path == crate::TRACE_PATH);
        Self {
            id: commit.id,
            message: commit.message,
            changes_only_the_trace,
        }
    }
}

/// A commit that names requirements in its `Req` trailer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitCitation {
    /// The commit's short hash and subject.
    pub commit: String,
    /// The requirements it names.
    pub requirements: Vec<Id>,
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
    /// The citations of tests and proofs.
    pub citations: Vec<Citation>,
    /// The commits whose `Req` trailers the trace lists, oldest first.
    pub commits: Vec<CommitCitation>,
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
    let mut findings: Vec<Finding> = [
        &requirements.findings,
        &hazards.findings,
        &nonconformances.findings,
        &deviations.findings,
    ]
    .into_iter()
    .flatten()
    .cloned()
    .collect();
    let known = Known {
        requirements: requirements.rows.iter().map(|r| r.id.clone()).collect(),
        hazards: hazards.rows.iter().map(|h| h.id.clone()).collect(),
        deviations: deviations.rows.iter().map(|d| d.id.clone()).collect(),
        tracked: &snapshot.tracked,
    };
    findings.extend(repeated_ids(
        REQUIREMENTS_PATH,
        requirements.rows.iter().map(|r| (&r.id, r.line)),
    ));
    findings.extend(repeated_ids(
        HAZARDS_PATH,
        hazards.rows.iter().map(|h| (&h.id, h.line)),
    ));
    findings.extend(repeated_ids(
        NONCONFORMANCES_PATH,
        nonconformances.rows.iter().map(|n| (&n.id, n.line)),
    ));
    findings.extend(repeated_ids(
        DEVIATIONS_PATH,
        deviations.rows.iter().map(|d| (&d.id, d.line)),
    ));
    findings.extend(judge_requirement_rows(&requirements.rows, &known));
    for entry in &nonconformances.rows {
        let at = Location::line(NONCONFORMANCES_PATH, entry.line);
        findings.extend(
            entry
                .requirements
                .iter()
                .filter_map(|id| known.missing(id, &at)),
        );
    }
    findings.extend(parent_cycles(&requirements.rows));
    let (citations, citation_findings) = read_all_citations(snapshot, &known);
    findings.extend(citation_findings);
    let (commits, commit_findings) = read_commit_citations(&snapshot.commits, &known);
    findings.extend(commit_findings);
    Ok(Assessment {
        requirements: requirements.rows,
        hazards: hazards.rows,
        nonconformances: nonconformances.rows,
        citations,
        commits,
        findings,
    })
}

/// The IDs that exist, to judge citations against.
struct Known<'a> {
    requirements: BTreeSet<Id>,
    hazards: BTreeSet<Id>,
    deviations: BTreeSet<Id>,
    tracked: &'a BTreeSet<String>,
}

impl Known<'_> {
    fn missing(&self, id: &Id, at: &Location) -> Option<Finding> {
        let (exists, record) = match id.kind() {
            IdKind::Requirement => (self.requirements.contains(id), REQUIREMENTS_PATH),
            IdKind::Hazard => (self.hazards.contains(id), HAZARDS_PATH),
            IdKind::Deviation => (self.deviations.contains(id), DEVIATIONS_PATH),
            IdKind::Adr => (self.has_adr(id), "docs/adr/"),
            IdKind::Nonconformance => (true, NONCONFORMANCES_PATH),
        };
        (!exists).then(|| {
            Finding::refusal(
                at.clone(),
                format!("{id} is cited and does not exist in {record}"),
                "Cite an ID that exists, or add it",
            )
        })
    }

    fn has_adr(&self, id: &Id) -> bool {
        let prefix = format!("docs/adr/{}-", id.number());
        self.tracked.iter().any(|path| {
            path.starts_with(&prefix)
                && Path::new(path)
                    .extension()
                    .is_some_and(|extension| extension == "md")
                && !path[prefix.len()..].contains('/')
        })
    }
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

fn repeated_ids<'a>(path: &str, ids: impl Iterator<Item = (&'a Id, LineNumber)>) -> Vec<Finding> {
    let mut seen = BTreeSet::new();
    ids.filter(|(id, _)| !seen.insert(*id))
        .map(|(id, line)| {
            Finding::refusal(
                Location::line(path, line),
                format!("{id} is used by an earlier row"),
                "Give the row an ID of its own; IDs are never reused",
            )
        })
        .collect()
}

fn judge_requirement_rows(requirements: &[Requirement], known: &Known<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for requirement in requirements {
        let at = Location::line(REQUIREMENTS_PATH, requirement.line);
        findings.extend(
            requirement
                .parent
                .iter()
                .filter_map(|id| known.missing(id, &at)),
        );
        findings.extend(
            requirement
                .hazards
                .iter()
                .filter_map(|id| known.missing(id, &at)),
        );
    }
    findings
}

/// One finding per cycle of parents, at the row of the cycle that comes first in the file.
fn parent_cycles(requirements: &[Requirement]) -> Vec<Finding> {
    let parents: BTreeMap<&Id, &Id> = requirements
        .iter()
        .filter_map(|r| Some((&r.id, r.parent.as_ref()?)))
        .collect();
    let lines: BTreeMap<&Id, LineNumber> = requirements.iter().map(|r| (&r.id, r.line)).collect();
    let mut cycles: BTreeSet<Vec<&Id>> = BTreeSet::new();
    for start in parents.keys() {
        let mut path: Vec<&Id> = vec![start];
        while let Some(&next) = path.last().and_then(|id| parents.get(id)) {
            if let Some(position) = path.iter().position(|id| *id == next) {
                let mut cycle = path[position..].to_vec();
                cycle.sort();
                cycles.insert(cycle);
                break;
            }
            path.push(next);
        }
    }
    cycles
        .into_iter()
        .map(|cycle| {
            let first_line = cycle
                .iter()
                .filter_map(|id| lines.get(*id))
                .min()
                .copied()
                .unwrap_or(LineNumber::FIRST);
            let names: Vec<&str> = cycle.iter().map(|id| id.as_str()).collect();
            Finding::refusal(
                Location::line(REQUIREMENTS_PATH, first_line),
                format!("the parents of {} form a cycle", names.join(", ")),
                "Give each requirement a parent above it, or `—`",
            )
        })
        .collect()
}

fn read_all_citations(snapshot: &Snapshot, known: &Known<'_>) -> (Vec<Citation>, Vec<Finding>) {
    let reached = reached_rust_files(snapshot);
    let mut citations = Vec::new();
    let mut findings = Vec::new();
    for (path, text) in &snapshot.files {
        let (found, problems) = read_citations(path, text);
        findings.extend(problems);
        if has_extension(path, "rs") && !reached.contains(path) {
            findings.extend(found.iter().map(|citation| never_runs(path, citation)));
            continue;
        }
        for citation in &found {
            findings
                .extend(known.missing(&citation.requirement, &Location::line(path, citation.line)));
        }
        citations.extend(found);
    }
    (citations, findings)
}

fn never_runs(path: &str, citation: &Citation) -> Finding {
    Finding::refusal(
        Location::line(path, citation.line),
        "the test below this Verifies line is in a file that no `mod` of its crate reaches, so it never runs",
        "Declare the file with `mod` in its crate, or cite the requirement from a test that runs",
    )
}

fn read_commit_citations(
    commits: &[TracedCommit],
    known: &Known<'_>,
) -> (Vec<CommitCitation>, Vec<Finding>) {
    let mut cited = Vec::new();
    let mut findings = Vec::new();
    for commit in commits {
        let message = Message::read(&commit.message);
        let mut requirements = Vec::new();
        for trailer in message.trailers() {
            let Some(kind) = TrailerKey::parse(trailer.key).and_then(TrailerKey::id_kind) else {
                continue;
            };
            let ids = parse_list(trailer.value, kind).unwrap_or_default();
            let at = Location::commit_line(&commit.id, trailer.line);
            findings.extend(ids.iter().filter_map(|id| known.missing(id, &at)));
            requirements.extend(
                ids.into_iter()
                    .filter(|id| id.kind() == IdKind::Requirement),
            );
        }
        if !commit.changes_only_the_trace && !requirements.is_empty() {
            cited.push(CommitCitation {
                commit: format!("{} {}", commit.id.short(), message.subject.text),
                requirements,
            });
        }
    }
    (cited, findings)
}

#[cfg(test)]
mod tests;
