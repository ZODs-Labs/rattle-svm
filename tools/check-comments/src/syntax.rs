//! Which comment syntax a tracked file uses, read from its name and, for a script, its first line.

use crate::lex::{Lexed, lex_clike};

/// The comment syntax of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Syntax {
    /// Rust and Rattle.
    CLike,
    /// A file whose comments this check cannot read: only its ticket IDs are judged.
    Plain,
}

impl Syntax {
    /// The syntax of the file at `path`.
    pub(crate) fn of(path: &str) -> Self {
        let name = path.rsplit('/').next().unwrap_or(path);
        match name.rsplit_once('.').map(|(_, extension)| extension) {
            Some("rs" | "rt") => Self::CLike,
            Some(_) | None => Self::Plain,
        }
    }

    /// The comments of a file.
    pub(crate) fn lex(self, text: &str) -> Lexed {
        match self {
            Self::CLike => lex_clike(text),
            Self::Plain => Lexed::default(),
        }
    }
}

#[cfg(test)]
mod tests;
