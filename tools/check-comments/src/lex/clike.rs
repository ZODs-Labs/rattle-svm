//! Comments in Rust and Rattle: `//` and nested `/* */`, outside strings and character literals.

use super::{Cursor, Escapes, Kind, Lexed};

/// The comments of a Rust or Rattle file.
pub(crate) fn lex_clike(text: &str) -> Lexed {
    let mut cursor = Cursor::new(text);
    let mut lexed = Lexed::default();
    while let Some(c) = cursor.peek(0) {
        if c.is_whitespace() {
            cursor.bump();
        } else if cursor.starts_with("//") {
            line_comment(&mut cursor, &mut lexed);
        } else if cursor.starts_with("/*") {
            block_comment(&mut cursor, &mut lexed);
        } else {
            let first_line = cursor.line();
            code_token(&mut cursor);
            lexed.code(first_line, cursor.line());
        }
    }
    lexed
}

fn line_comment(cursor: &mut Cursor, lexed: &mut Lexed) {
    let line = cursor.line();
    let body = cursor.take_line();
    let is_outer_doc = body.starts_with("///") && !body.starts_with("////");
    if is_outer_doc || body.starts_with("//!") {
        lexed.comment(line, Kind::Doc, &body[3..]);
    } else {
        lexed.comment(line, Kind::Line, &body[2..]);
    }
}

fn block_comment(cursor: &mut Cursor, lexed: &mut Lexed) {
    let line = cursor.line();
    let is_outer_doc =
        cursor.starts_with("/**") && !cursor.starts_with("/**/") && !cursor.starts_with("/***");
    let is_doc = is_outer_doc || cursor.starts_with("/*!");
    let body = cursor.take_nested("/*", "*/");
    if is_doc {
        lexed.comment(line, Kind::Doc, body.get(1..).unwrap_or_default());
    } else {
        lexed.comment(line, Kind::Block, &body);
    }
}

/// Skips one piece of code: a string, a character literal, a lifetime, a word or one character.
fn code_token(cursor: &mut Cursor) {
    let Some(c) = cursor.peek(0) else {
        return;
    };
    if c == '"' {
        cursor.skip_quoted("\"", "\"", Escapes::Backslash);
    } else if c == '\'' {
        skip_character_or_lifetime(cursor);
    } else if c.is_alphabetic() || c == '_' {
        word_or_prefixed_literal(cursor);
    } else {
        cursor.bump();
    }
}

fn word_or_prefixed_literal(cursor: &mut Cursor) {
    let mut word = String::new();
    while let Some(c) = cursor.peek(0).filter(|&c| c.is_alphanumeric() || c == '_') {
        word.push(c);
        cursor.bump();
    }
    match (word.as_str(), cursor.peek(0)) {
        ("r" | "br" | "cr", Some('"' | '#')) => skip_raw_string(cursor),
        ("b" | "c", Some('"')) => cursor.skip_quoted("\"", "\"", Escapes::Backslash),
        ("b", Some('\'')) => skip_character_or_lifetime(cursor),
        _ => {}
    }
}

/// Skips `#`s, a quote, the text, and the quote and `#`s that close it. A raw identifier such as
/// `r#match` is no string and is left as it is.
fn skip_raw_string(cursor: &mut Cursor) {
    let hashes = cursor.chars[cursor.at..]
        .iter()
        .take_while(|&&c| c == '#')
        .count();
    if cursor.peek(hashes) != Some('"') {
        return;
    }
    let close = format!("\"{}", "#".repeat(hashes));
    let open = format!("{}\"", "#".repeat(hashes));
    cursor.skip_quoted(&open, &close, Escapes::None);
}

/// A quote starts a character literal when an escape or a second quote follows; otherwise it
/// starts a lifetime or a label.
fn skip_character_or_lifetime(cursor: &mut Cursor) {
    if cursor.peek(1) == Some('\\') {
        cursor.advance(3);
        while let Some(c) = cursor.peek(0).filter(|&c| c != '\n') {
            cursor.bump();
            if c == '\'' {
                return;
            }
        }
    } else if cursor.peek(2) == Some('\'') {
        cursor.advance(3);
    } else {
        cursor.bump();
    }
}

#[cfg(test)]
mod tests;
