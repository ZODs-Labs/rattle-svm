//! The keys of an `AnTT` project file that let a project assume what it does not prove.

use check::json::{Json, Member, read_json};
use check::{CannotRun, Finding, Location};

use crate::allowed::Allowances;

/// The key whose entries name axioms the project may declare.
const AXIOMS: &str = "axioms";

/// The key whose entries switch on native extensions, trusted code inside the checker.
const NATIVE_EXTENSIONS: &str = "native-extensions";

/// The two lists a project file's entries are judged against.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lists<'a> {
    /// What may be assumed: axioms and holes.
    pub(crate) axioms: &'a Allowances,
    /// Which native extensions may be switched on.
    pub(crate) natives: &'a Allowances,
}

/// The findings on one project file: each `axioms` or `native-extensions` entry its list does not
/// allow for this file, and each such key that is not a list of names in quotes.
///
/// # Errors
/// When the file is not a JSON object.
pub(crate) fn judge_project(
    path: &str,
    text: &str,
    lists: Lists<'_>,
) -> Result<Vec<Finding>, CannotRun> {
    let cannot_read = |line, problem: &str| {
        CannotRun::new(
            format!("{path}:{line}: the project file cannot be read: {problem}"),
            "Fix it to a JSON object, as AnTT reads it",
        )
    };
    let Json::Object(members) =
        read_json(text).map_err(|error| cannot_read(error.line, &error.problem))?
    else {
        return Err(cannot_read(
            check::LineNumber::FIRST,
            "it is not a JSON object",
        ));
    };
    let mut findings = Vec::new();
    for member in &members {
        let (list, list_name) = match member.key.as_str() {
            AXIOMS => (lists.axioms, crate::AXIOMS_LIST),
            NATIVE_EXTENSIONS => (lists.natives, crate::NATIVES_LIST),
            _ => continue,
        };
        findings.extend(judge_entries(path, member, list, list_name));
    }
    Ok(findings)
}

fn judge_entries(path: &str, member: &Member, list: &Allowances, list_name: &str) -> Vec<Finding> {
    let at = Location::line(path, member.line);
    let key = &member.key;
    let Json::Array(items) = &member.value else {
        return vec![not_a_list(at, key)];
    };
    items
        .iter()
        .filter_map(|item| match item {
            Json::Text(entry) if list.allows(path, entry) => None,
            Json::Text(entry) => Some(Finding::refusal(
                at.clone(),
                format!("`{key}` holds {entry}, which {list_name} does not allow in this file"),
                format!("Prove it instead, or add `{path} {entry}` to {list_name} and say why in the commit"),
            )),
            Json::Object(_) | Json::Array(_) | Json::Other => Some(not_a_list(at.clone(), key)),
        })
        .collect()
}

fn not_a_list(at: Location, key: &str) -> Finding {
    Finding::refusal(
        at,
        format!("`{key}` is not a list of names in quotes"),
        "Write it as AnTT reads it: a list of names in quotes",
    )
}

#[cfg(test)]
mod tests;
