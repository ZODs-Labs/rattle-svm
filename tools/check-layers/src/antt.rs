//! The paths of an `AnTT` project file: the folders its modules are read from.

use check::LineNumber;

use crate::json::{Json, JsonError, Member, read_json};

/// The name of an `AnTT` project file.
pub(crate) const PROJECT_FILE: &str = "antt-project.json";

/// The key of a project file that names the folder of its own modules.
const SRC: &str = "src";

/// The key of a project file that maps module names to the folders of other projects.
const MOUNTS: &str = "mounts";

/// A path that a project file names as a folder of modules, as written, and the line it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProjectPath {
    pub(crate) written: String,
    pub(crate) line: LineNumber,
}

/// Every path of a project file, in the order written: its `src` and each mount, the two keys that
/// `AnTT` reads as folders (Rattle's `antt/crates/antt-elab/src/project/file.rs`).
pub(crate) fn read_paths(text: &str) -> Result<Vec<ProjectPath>, JsonError> {
    let Json::Object(members) = read_json(text)? else {
        return Err(not_a_project(
            LineNumber::FIRST,
            "the file is not a JSON object",
        ));
    };
    if !members.iter().any(|member| member.key == MOUNTS) {
        return Err(not_a_project(LineNumber::FIRST, "the file has no `mounts`"));
    }
    let mut paths = Vec::new();
    for member in &members {
        match member.key.as_str() {
            SRC => paths.push(path_of(member, "`src` is not a path in quotes")?),
            MOUNTS => paths.extend(read_mounts(member)?),
            _ => {}
        }
    }
    Ok(paths)
}

fn read_mounts(mounts: &Member) -> Result<Vec<ProjectPath>, JsonError> {
    let Json::Object(members) = &mounts.value else {
        return Err(not_a_project(mounts.line, "`mounts` is not an object"));
    };
    (members.iter())
        .map(|member| {
            let problem = format!("the mount `{}` is not a path in quotes", member.key);
            path_of(member, &problem)
        })
        .collect()
}

fn path_of(member: &Member, problem: &str) -> Result<ProjectPath, JsonError> {
    match &member.value {
        Json::Text(written) => Ok(ProjectPath {
            written: written.clone(),
            line: member.line,
        }),
        Json::Object(_) | Json::Array(_) | Json::Other => Err(not_a_project(member.line, problem)),
    }
}

fn not_a_project(line: LineNumber, problem: &str) -> JsonError {
    JsonError {
        line,
        problem: problem.to_owned(),
    }
}

#[cfg(test)]
mod tests;
