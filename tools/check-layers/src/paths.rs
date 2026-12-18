//! Paths from the repository's root, and where a path written in a project file leads.

/// Where a path written in a file leads, read without touching the disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Resolved {
    /// To this path from the root, without a final `/`; empty for the root itself.
    Inside(String),
    /// Above the root: something outside the repository, not judged here.
    Outside,
    /// An absolute path, which means something else on every clone.
    Absolute,
}

/// Where `written` leads from `folder`, a folder from the root without a final `/`.
pub(crate) fn resolve(folder: &str, written: &str) -> Resolved {
    if is_absolute(written) {
        return Resolved::Absolute;
    }
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in written.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Resolved::Outside;
                }
            }
            _ => parts.push(part),
        }
    }
    Resolved::Inside(parts.join("/"))
}

/// The folder that holds `path`, without a final `/`; empty for a file at the root.
pub(crate) fn folder_of(path: &str) -> &str {
    path.rfind('/').map_or("", |end| &path[..end])
}

/// The file name at the end of `path`.
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Whether `path` lies in `folder` or below it; every path lies in the root, written as empty.
pub(crate) fn is_within(path: &str, folder: &str) -> bool {
    folder.is_empty()
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn is_absolute(written: &str) -> bool {
    let bytes = written.as_bytes();
    written.starts_with('/')
        || written.starts_with('\\')
        || written.starts_with('~')
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
}

#[cfg(test)]
mod tests;
