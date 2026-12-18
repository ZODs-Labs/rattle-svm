//! The comments of a file, line by line, as each family of syntax writes them.

use std::collections::BTreeSet;

use check::LineNumber;

mod antt;
mod clike;
mod hash;
mod markdown;

pub(crate) use antt::lex_antt;
pub(crate) use clike::lex_clike;
pub(crate) use hash::{HashStyle, lex_hash};
pub(crate) use markdown::lex_markdown;

/// What a comment is for, which decides the rules it meets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A doc comment: only its requirement IDs are judged.
    Doc,
    /// A comment that runs to the end of its line.
    Line,
    /// A comment between an opener and a closer, or an HTML comment in Markdown.
    Block,
    /// Free text judged as a comment, such as the header of a patch.
    Prose,
}

/// The part of one comment that stands on one line, without its markers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CommentLine {
    pub(crate) line: LineNumber,
    pub(crate) kind: Kind,
    pub(crate) text: String,
}

/// A file's comments, and the lines that hold anything else.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Lexed {
    pub(crate) comments: Vec<CommentLine>,
    pub(crate) code_lines: BTreeSet<LineNumber>,
}

impl Lexed {
    fn comment(&mut self, line: LineNumber, kind: Kind, text: &str) {
        for (offset, part) in text.split('\n').enumerate() {
            self.comments.push(CommentLine {
                line: LineNumber::at_index(line.get() - 1 + offset),
                kind,
                text: part.to_owned(),
            });
        }
    }

    fn code(&mut self, from_line: LineNumber, to_line: LineNumber) {
        let numbers = from_line.get()..=to_line.get();
        self.code_lines
            .extend(numbers.map(|number| LineNumber::at_index(number - 1)));
    }
}

/// Every line of `text` as free text, numbered from 1.
pub(crate) fn lex_prose(text: &str) -> Lexed {
    let mut lexed = Lexed::default();
    for (index, line) in text.lines().enumerate() {
        lexed.comment(LineNumber::at_index(index), Kind::Prose, line);
    }
    lexed
}

/// A position in a text, counted in characters, with the index of the line it is on.
struct Cursor {
    chars: Vec<char>,
    at: usize,
    line_index: usize,
}

impl Cursor {
    fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            at: 0,
            line_index: 0,
        }
    }

    fn line(&self) -> LineNumber {
        LineNumber::at_index(self.line_index)
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.at + offset).copied()
    }

    fn starts_with(&self, prefix: &str) -> bool {
        prefix
            .chars()
            .enumerate()
            .all(|(offset, c)| self.peek(offset) == Some(c))
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek(0)?;
        self.at += 1;
        if c == '\n' {
            self.line_index += 1;
        }
        Some(c)
    }

    fn advance(&mut self, count: usize) {
        for _ in 0..count {
            self.bump();
        }
    }

    /// Takes the rest of the line, leaving its line break.
    fn take_line(&mut self) -> String {
        let mut taken = String::new();
        while let Some(c) = self.peek(0).filter(|&c| c != '\n') {
            taken.push(c);
            self.at += 1;
        }
        taken
    }

    /// Takes a block comment that starts here with `open`, nesting, to past its `close` or the
    /// end of the text, and returns what stands between them.
    fn take_nested(&mut self, open: &str, close: &str) -> String {
        self.advance(open.chars().count());
        let mut depth = 1;
        let mut body = String::new();
        while let Some(c) = self.peek(0) {
            if self.starts_with(open) {
                depth += 1;
                body.push_str(open);
                self.advance(open.chars().count());
            } else if self.starts_with(close) {
                self.advance(close.chars().count());
                depth -= 1;
                if depth == 0 {
                    break;
                }
                body.push_str(close);
            } else {
                body.push(c);
                self.bump();
            }
        }
        body
    }

    /// Skips quoted text that starts here with `open`, to past `close` or the end of the text.
    /// With `escapes`, a backslash hides the character after it.
    fn skip_quoted(&mut self, open: &str, close: &str, escapes: Escapes) {
        self.advance(open.chars().count());
        while let Some(c) = self.peek(0) {
            if escapes == Escapes::Backslash && c == '\\' {
                self.advance(2);
            } else if self.starts_with(close) {
                self.advance(close.chars().count());
                return;
            } else {
                self.bump();
            }
        }
    }
}

/// Whether a backslash escapes the next character in quoted text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Escapes {
    None,
    Backslash,
}

#[cfg(test)]
mod tests;
