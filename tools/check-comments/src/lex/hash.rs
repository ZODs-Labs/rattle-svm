//! Comments that start with `#`: shell, TOML, YAML, Bazel and container files, each with its own
//! quotes and its own rule for where a `#` starts a comment.

use super::{Cursor, Escapes, Kind, Lexed};

/// The family of a file whose comments start with `#`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HashStyle {
    /// A `#` at the start of a word; a first-line `#!` is no comment.
    Shell,
    /// A `#` anywhere outside a string.
    Toml,
    /// A `#` at the start of a line or after a space.
    Yaml,
    /// Bazel's Starlark: a `#` anywhere outside a string.
    Starlark,
    /// A `#` only where nothing but spaces stands before it on its line.
    Container,
}

/// How quoted text opens and closes.
struct Quote {
    open: &'static str,
    close: &'static str,
    escapes: Escapes,
}

const fn quote(open: &'static str, close: &'static str, escapes: Escapes) -> Quote {
    Quote {
        open,
        close,
        escapes,
    }
}

const SHELL_QUOTES: [Quote; 2] = [
    quote("'", "'", Escapes::None),
    quote("\"", "\"", Escapes::Backslash),
];
const TOML_QUOTES: [Quote; 4] = [
    quote("\"\"\"", "\"\"\"", Escapes::Backslash),
    quote("'''", "'''", Escapes::None),
    quote("\"", "\"", Escapes::Backslash),
    quote("'", "'", Escapes::None),
];
const STARLARK_QUOTES: [Quote; 4] = [
    quote("\"\"\"", "\"\"\"", Escapes::Backslash),
    quote("'''", "'''", Escapes::Backslash),
    quote("\"", "\"", Escapes::Backslash),
    quote("'", "'", Escapes::Backslash),
];

impl HashStyle {
    fn quotes(self) -> &'static [Quote] {
        match self {
            Self::Shell | Self::Yaml => &SHELL_QUOTES,
            Self::Toml => &TOML_QUOTES,
            Self::Starlark => &STARLARK_QUOTES,
            Self::Container => &[],
        }
    }

    fn begins_comment(self, previous: Option<char>, is_line_blank: bool) -> bool {
        let after_space = previous.is_none_or(char::is_whitespace);
        match self {
            Self::Shell => after_space || previous.is_some_and(|c| ";&|()".contains(c)),
            Self::Toml | Self::Starlark => true,
            Self::Yaml => after_space,
            Self::Container => is_line_blank,
        }
    }

    /// YAML quotes only a whole scalar, so the `'` in `it's` opens nothing.
    fn may_open_quote(self, previous: Option<char>) -> bool {
        match self {
            Self::Yaml => previous.is_none_or(|c| c.is_whitespace() || "[{,".contains(c)),
            Self::Shell | Self::Toml | Self::Starlark | Self::Container => true,
        }
    }
}

/// The comments of a file of the given family.
pub(crate) fn lex_hash(text: &str, style: HashStyle) -> Lexed {
    let mut cursor = Cursor::new(text);
    let mut lexed = Lexed::default();
    if style == HashStyle::Shell && cursor.starts_with("#!") {
        cursor.take_line();
    }
    let mut previous = None;
    let mut is_line_blank = true;
    while let Some(c) = cursor.peek(0) {
        if c.is_whitespace() {
            cursor.bump();
            previous = (c != '\n').then_some(c);
            if c == '\n' {
                is_line_blank = true;
            }
        } else if c == '#' && style.begins_comment(previous, is_line_blank) {
            let line = cursor.line();
            let body = cursor.take_line();
            lexed.comment(line, Kind::Line, &body[1..]);
        } else {
            let first_line = cursor.line();
            previous = Some(code_token(&mut cursor, style, previous));
            lexed.code(first_line, cursor.line());
            is_line_blank = false;
        }
    }
    lexed
}

/// Skips one piece of code, quoted text or one character, and returns the last character skipped.
fn code_token(cursor: &mut Cursor, style: HashStyle, previous: Option<char>) -> char {
    let start = cursor.at;
    if style == HashStyle::Shell && cursor.peek(0) == Some('\\') {
        cursor.advance(2);
    } else if let Some(quote) = style
        .quotes()
        .iter()
        .find(|q| style.may_open_quote(previous) && cursor.starts_with(q.open))
    {
        cursor.skip_quoted(quote.open, quote.close, quote.escapes);
    } else {
        cursor.bump();
    }
    cursor.chars[start..cursor.at]
        .last()
        .copied()
        .unwrap_or(' ')
}

#[cfg(test)]
mod tests;
