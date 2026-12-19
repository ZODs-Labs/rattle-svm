//! The paths of ours that the code spans of a trusted row name, each with the cell that names it.

use check::LineNumber;
use check::layers::Layers;
use check::tables::Row;

/// Which cell of a trusted row names a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cell {
    /// The first: what the row trusts.
    What,
    /// The second: which version of it the row trusts, and where that version is pinned.
    Version,
    /// Any later one: where it is in use, why it is believed, and what that does not cover.
    Other,
}

impl Cell {
    /// Whether a file of the trusted layer that this cell names is listed by its row.
    pub(crate) fn lists_what_is_trusted(self) -> bool {
        match self {
            Self::What | Self::Version => true,
            Self::Other => false,
        }
    }

    fn at(index: usize) -> Self {
        match index {
            0 => Self::What,
            1 => Self::Version,
            _ => Self::Other,
        }
    }
}

/// A path of ours, as a trusted row names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NamedPath<'a> {
    /// The path, less a leading `./`: a file, or a folder with or without its closing `/`.
    pub(crate) path: &'a str,
    /// The cell that names it.
    pub(crate) cell: Cell,
    /// The row's line in the list.
    pub(crate) line: LineNumber,
}

impl NamedPath<'_> {
    /// Whether the path names the file at `file`, as that file or as a folder that holds it.
    pub(crate) fn names(&self, file: &str) -> bool {
        let folder = self.path.strip_suffix('/').unwrap_or(self.path);
        file == self.path
            || file
                .strip_prefix(folder)
                .is_some_and(|rest| rest.starts_with('/'))
    }
}

/// The paths of ours that `row` names: the first word of each code span in its cells, less a
/// leading `./`, when a row of the dependency table holds that word.
pub(crate) fn named_paths<'a>(row: &Row<'a>, layers: &Layers) -> Vec<NamedPath<'a>> {
    let mut named = Vec::new();
    for (index, cell) in row.cells.iter().copied().enumerate() {
        for span in code_spans(cell) {
            let Some(word) = span.split_whitespace().next() else {
                continue;
            };
            let path = word.strip_prefix("./").unwrap_or(word);
            if layers.row_of(path).is_some() {
                named.push(NamedPath {
                    path,
                    cell: Cell::at(index),
                    line: row.line,
                });
            }
        }
    }
    named
}

/// The text between each pair of backticks in `cell`; a backtick left unpaired opens no span.
fn code_spans(cell: &str) -> impl Iterator<Item = &str> {
    let closed = cell.matches('`').count() / 2;
    cell.split('`').skip(1).step_by(2).take(closed)
}
