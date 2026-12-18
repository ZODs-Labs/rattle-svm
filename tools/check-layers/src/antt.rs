//! The paths of an `AnTT` project file: the folders its modules are read from.

use check::LineNumber;

use crate::json::{Json, JsonError, read_json};

/// The name of an `AnTT` project file.
pub(crate) const PROJECT_FILE: &str = "antt-project.json";

/// Where the toolchain's container mounts the pinned Rattle checkout, so a mount below it names
/// Rattle's own files, outside the repository.
const RATTLE_CHECKOUT: &str = "/rattle/";

/// Whether a mount's path names a file of the pinned Rattle checkout in the toolchain's container.
/// A path that climbs with `..` could leave the checkout, so it never counts.
pub(crate) fn is_in_rattle(path: &str) -> bool {
    path.starts_with(RATTLE_CHECKOUT) && !path.split('/').any(|part| part == "..")
}

/// A path that a project file names as a folder of modules, as written, and the line it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProjectPath {
    pub(crate) written: String,
    pub(crate) line: LineNumber,
}

/// Every path of a project file, in order.
pub(crate) fn read_paths(text: &str) -> Result<Vec<ProjectPath>, JsonError> {
    let Json::Object(members) = read_json(text)? else {
        return Err(not_a_project(
            LineNumber::FIRST,
            "the file is not a JSON object",
        ));
    };
    let Some(mounts) = members.iter().find(|member| member.key == "mounts") else {
        return Err(not_a_project(LineNumber::FIRST, "the file has no `mounts`"));
    };
    let Json::Object(mounts_members) = &mounts.value else {
        return Err(not_a_project(mounts.line, "`mounts` is not an object"));
    };
    mounts_members
        .iter()
        .map(|member| match &member.value {
            Json::Text(path) => Ok(ProjectPath {
                written: path.clone(),
                line: member.line,
            }),
            Json::Object(_) | Json::Array(_) | Json::Other => Err(not_a_project(
                member.line,
                &format!("the mount `{}` is not a path in quotes", member.key),
            )),
        })
        .collect()
}

fn not_a_project(line: LineNumber, problem: &str) -> JsonError {
    JsonError {
        line,
        problem: problem.to_owned(),
    }
}

#[cfg(test)]
mod tests;
