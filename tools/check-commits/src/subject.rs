//! The subject line: `type(scope): what is now true`, and the scope's tie to the files changed.

use check::git::Change;
use check::{Finding, LineNumber, Location};

use crate::judge::{MAX_SUBJECT_CHARACTERS, TYPES};
use check::message::Line;

/// Subject starts of commits that park unfinished work and never land.
const PARKING_PREFIXES: [&str; 3] = ["wip:", "fixup!", "squash!"];

const FORM: &str = "Write it as `type(scope): what is now true`";

/// Every finding on a subject, given the files its commit changes.
#[must_use]
pub fn judge_subject(
    subject: &Line<'_>,
    changes: &[Change],
    at: impl Fn(LineNumber) -> Location,
) -> Vec<Finding> {
    let refuse =
        |problem: String, remedy: &str| Finding::refusal(at(subject.number), problem, remedy);
    let lowercase = subject.text.to_ascii_lowercase();
    if let Some(prefix) = PARKING_PREFIXES.iter().find(|p| lowercase.starts_with(*p)) {
        let problem =
            format!("the subject starts with `{prefix}`, which marks work that must not land");
        return vec![refuse(
            problem,
            "Fold the work into the commit it belongs to",
        )];
    }
    let mut findings = Vec::new();
    let characters = subject.text.chars().count();
    if characters > MAX_SUBJECT_CHARACTERS {
        let problem =
            format!("the subject is {characters} characters, over {MAX_SUBJECT_CHARACTERS}");
        findings.push(refuse(problem, "Shorten it and say the rest in the body"));
    }
    match split_subject(subject.text) {
        Err(problem) => findings.push(refuse(problem, FORM)),
        Ok(parts) => {
            findings.extend(
                judge_parts(&parts)
                    .into_iter()
                    .map(|problem| refuse(problem, FORM)),
            );
            if is_valid_scope(parts.scope) && !scope_names_a_change(parts.scope, changes) {
                let problem = format!(
                    "the scope `{}` names no file or folder the commit changes",
                    parts.scope
                );
                findings.push(refuse(
                    problem,
                    "Name the folder or file the commit changes",
                ));
            }
        }
    }
    findings
}

/// The three parts of a subject.
struct Parts<'a> {
    kind: &'a str,
    scope: &'a str,
    description: &'a str,
}

fn split_subject(text: &str) -> Result<Parts<'_>, String> {
    let not_in_form = || "the subject is not in the form `type(scope): description`".to_owned();
    let (kind, rest) = text.split_once('(').ok_or_else(not_in_form)?;
    let (scope, description) = rest.split_once("): ").ok_or_else(not_in_form)?;
    Ok(Parts {
        kind,
        scope,
        description,
    })
}

fn judge_parts(parts: &Parts<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    if !TYPES.contains(&parts.kind) {
        problems.push(format!(
            "`{}` is not a commit type of the standard",
            parts.kind
        ));
    }
    if !is_valid_scope(parts.scope) {
        problems.push(format!(
            "the scope `{}` is not lowercase letters, digits and `-`",
            parts.scope
        ));
    }
    let description = parts.description;
    if description.is_empty() || description.trim() != description {
        problems.push("the description is empty or starts or ends with a space".to_owned());
    } else if description.ends_with('.') {
        problems.push("the subject ends with a full stop".to_owned());
    }
    problems
}

fn is_valid_scope(scope: &str) -> bool {
    !scope.is_empty()
        && scope
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Whether the scope equals, ignoring case, a path component or a file name without its last
/// extension of a changed file. A leading dot is not part of a name.
fn scope_names_a_change(scope: &str, changes: &[Change]) -> bool {
    changes.iter().any(|change| {
        let components: Vec<&str> = change.path.split('/').collect();
        let file_name = components.last().map(|name| name.trim_start_matches('.'));
        let stem = file_name.map(|name| name.rsplit_once('.').map_or(name, |(stem, _)| stem));
        components
            .iter()
            .map(|component| component.trim_start_matches('.'))
            .chain(stem)
            .any(|name| name.eq_ignore_ascii_case(scope))
    })
}

#[cfg(test)]
mod tests;
