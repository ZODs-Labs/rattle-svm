//! Comments in `AnTT`: `--` to the end of the line and nested `{- -}`, outside quoted text.
//!
//! `--` starts a comment only at the start of a line or after a space or one of `()[]{},;`,
//! after the rule in `antt/crates/antt-elab/src/token.rs` of the pinned Rattle, so `a--b` holds
//! none.

use super::{Cursor, Escapes, Kind, Lexed};

/// The characters after which `--` starts a comment, besides a space.
const DELIMITERS: &str = "()[]{},;";

/// The comments of an `AnTT` file.
pub(crate) fn lex_antt(text: &str) -> Lexed {
    let mut cursor = Cursor::new(text);
    let mut lexed = Lexed::default();
    let mut previous: Option<char> = None;
    while let Some(c) = cursor.peek(0) {
        let line = cursor.line();
        if c.is_whitespace() {
            cursor.bump();
            previous = Some(c);
        } else if cursor.starts_with("{-") {
            let body = cursor.take_nested("{-", "-}");
            lexed.comment(line, Kind::Block, &body);
            previous = Some('}');
        } else if cursor.starts_with("--")
            && previous.is_none_or(|p| p.is_whitespace() || DELIMITERS.contains(p))
        {
            let body = cursor.take_line();
            lexed.comment(line, Kind::Line, &body[2..]);
        } else {
            if c == '"' {
                cursor.skip_quoted("\"", "\"", Escapes::Backslash);
            } else {
                cursor.bump();
            }
            lexed.code(line, cursor.line());
            previous = Some(c);
        }
    }
    lexed
}

#[cfg(test)]
mod tests;
