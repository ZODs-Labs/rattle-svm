//! The `Verifies` doc lines of tests and proofs, each tied to the test or definition below it.

use check::ids::{Id, parse_verifies};
use check::paths::{has_extension, is_in_tests_or_proofs};
use check::{Finding, LineNumber, Location};

/// A requirement that a test or proof says it verifies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Citation {
    /// The requirement.
    pub requirement: Id,
    /// The test or definition, as `<path>::<name>`.
    pub verifier: String,
    /// The `Verifies` line.
    pub line: LineNumber,
}

/// Leading words of an `AnTT` definition line that come before its name.
const ANTT_MODIFIERS: [&str; 5] = ["abbrev", "pub", "unfoldable", "data", "record"];

/// Leading words of a Rust function line that come before `fn`.
const RUST_MODIFIERS: [&str; 5] = ["pub", "pub(crate)", "async", "const", "unsafe"];

/// The citations in one tracked text file, and a finding for each `Verifies` line that is
/// malformed, cannot be tied to a test or definition, or stands in a file type this check cannot read.
#[must_use]
pub fn read_citations(path: &str, text: &str) -> (Vec<Citation>, Vec<Finding>) {
    let lines: Vec<&str> = text.lines().collect();
    if has_extension(path, "md") {
        return (Vec::new(), Vec::new());
    }
    let mut citations = Vec::new();
    let mut findings = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some((marker, words)) = verifies_words(line) else {
            continue;
        };
        let at = Location::line(path, LineNumber::at_index(index));
        match tie(path, marker, &lines[index + 1..]) {
            Err(problem) => findings.push(Finding::refusal(at, problem.0, problem.1)),
            Ok(name) => match parse_verifies(words) {
                None => findings.push(Finding::refusal(
                    at,
                    "the Verifies line is not of the form `Verifies RQ-<AREA>-<NNN>.`",
                    "Name each requirement by its ID, separated by a comma and a space, and end with a full stop",
                )),
                Some(ids) => citations.extend(ids.into_iter().map(|requirement| Citation {
                    requirement,
                    verifier: format!("{path}::{name}"),
                    line: LineNumber::at_index(index),
                })),
            },
        }
    }
    (citations, findings)
}

/// A line whose text after a comment marker starts with `Verifies RQ-`: the marker and that text.
fn verifies_words(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start();
    let marker = ["///", "//", "--", "#"]
        .into_iter()
        .find(|m| trimmed.starts_with(m))?;
    let words = trimmed[marker.len()..].trim_start();
    words.starts_with("Verifies RQ-").then_some((marker, words))
}

/// The name of the test or definition a `Verifies` line names, or why there is none.
fn tie(path: &str, marker: &str, below: &[&str]) -> Result<String, (String, &'static str)> {
    let in_tests = is_in_tests_or_proofs(path);
    let kind = ["rs", "antt", "sh"].map(|extension| has_extension(path, extension));
    match (kind, marker) {
        ([true, _, _], "///") => tie_to_test(below),
        ([_, true, _], "--") if in_tests => tie_to_definition(below),
        ([_, _, true], "#") if in_tests => tie_to_shell_check(below),
        ([_, true, _], "--") => Err((
            "a Verifies line in AnTT stands outside a tests/ or proofs/ folder".to_owned(),
            "Move the proof into a tests/ or proofs/ folder",
        )),
        ([_, _, true], "#") => Err((
            "a Verifies line in a shell script stands outside a tests/ or proofs/ folder"
                .to_owned(),
            "Move the test into a tests/ folder",
        )),
        _ => Err((
            "check-trace cannot read a Verifies line in this kind of file or comment".to_owned(),
            "Cite requirements from a `///` line above a Rust test, a `--` line above an AnTT proof, or a `#` line above a shell test's `check` line",
        )),
    }
}

fn tie_to_test(below: &[&str]) -> Result<String, (String, &'static str)> {
    let not_a_test = || {
        (
            "the Verifies line is not directly above a function marked #[test]".to_owned(),
            "Put it on the line above the test's attributes",
        )
    };
    let attributes = below
        .iter()
        .take_while(|line| line.trim_start().starts_with("#["))
        .count();
    if !below[..attributes]
        .iter()
        .any(|line| line.trim() == "#[test]")
    {
        return Err(not_a_test());
    }
    if below[..attributes]
        .iter()
        .any(|line| line.trim_start().starts_with("#[ignore"))
    {
        return Err((
            "the Verifies line stands above a test marked #[ignore], which never runs".to_owned(),
            "Let the test run, or cite the requirement from a test that does",
        ));
    }
    let mut words = below
        .get(attributes)
        .ok_or_else(not_a_test)?
        .split_whitespace();
    let name = words
        .find(|word| !RUST_MODIFIERS.contains(word))
        .filter(|word| *word == "fn")
        .and_then(|_| words.next());
    let name = name
        .and_then(|word| word.split(['(', '<']).next())
        .filter(|name| !name.is_empty());
    name.map(str::to_owned).ok_or_else(not_a_test)
}

/// The sentence of the `check "<sentence>" ...` line directly below, as the toolchain's shell tests
/// name each case.
fn tie_to_shell_check(below: &[&str]) -> Result<String, (String, &'static str)> {
    let sentence = below
        .first()
        .and_then(|line| line.trim_start().strip_prefix("check \""))
        .and_then(|rest| rest.split_once('"'))
        .map(|(sentence, _)| sentence)
        .filter(|sentence| !sentence.is_empty());
    sentence.map(str::to_owned).ok_or_else(|| {
        (
            "the Verifies line is not directly above a `check \"<sentence>\"` line".to_owned(),
            "Put it on the line above the check it cites",
        )
    })
}

fn tie_to_definition(below: &[&str]) -> Result<String, (String, &'static str)> {
    let not_a_definition = || {
        (
            "the Verifies line is not directly above a definition".to_owned(),
            "Put it on the line above the definition's signature",
        )
    };
    let line = below
        .first()
        .filter(|line| line.contains(" : "))
        .ok_or_else(not_a_definition)?;
    let name = line
        .split_whitespace()
        .find(|word| !ANTT_MODIFIERS.contains(word));
    let name = name
        .and_then(|word| word.split(['{', '(']).next())
        .filter(|name| !name.is_empty() && *name != ":");
    name.map(str::to_owned).ok_or_else(not_a_definition)
}

#[cfg(test)]
mod tests;
