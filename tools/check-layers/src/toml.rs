//! A reader for the part of TOML that Cargo manifests use, keeping the line of every string.
//!
//! It reads tables, arrays of tables, dotted keys, the four kinds of string, inline tables and
//! arrays over several lines. Values that are not strings are read and dropped.

use check::LineNumber;

/// A string value, the whole key that leads to it, and the line it starts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) key: Vec<String>,
    pub(crate) text: String,
    pub(crate) line: LineNumber,
}

/// Why a manifest could not be read, and at which line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TomlError {
    pub(crate) line: LineNumber,
    pub(crate) problem: String,
}

/// Every string value in `text`, in order. A value in an array carries the array's key, and a
/// table of an array of tables carries the array's key without an index.
pub(crate) fn read_strings(text: &str) -> Result<Vec<Entry>, TomlError> {
    let mut reader = Reader {
        chars: text.chars().collect(),
        at: 0,
        line_index: 0,
        entries: Vec::new(),
    };
    reader.document()?;
    Ok(reader.entries)
}

struct Reader {
    chars: Vec<char>,
    at: usize,
    line_index: usize,
    entries: Vec<Entry>,
}

impl Reader {
    fn document(&mut self) -> Result<(), TomlError> {
        let mut table = Vec::new();
        loop {
            self.skip_blank_lines();
            match self.peek() {
                None => return Ok(()),
                Some('[') => table = self.header()?,
                Some(_) => {
                    let mut key = table.clone();
                    key.extend(self.key()?);
                    self.expect('=')?;
                    self.skip_spaces();
                    self.value(&key)?;
                }
            }
            self.end_of_line()?;
        }
    }

    fn header(&mut self) -> Result<Vec<String>, TomlError> {
        self.bump();
        let is_array = self.eat('[');
        let key = self.key()?;
        self.expect(']')?;
        if is_array {
            self.expect(']')?;
        }
        Ok(key)
    }

    fn key(&mut self) -> Result<Vec<String>, TomlError> {
        let mut key = Vec::new();
        loop {
            self.skip_spaces();
            key.push(self.simple_key()?);
            self.skip_spaces();
            if !self.eat('.') {
                return Ok(key);
            }
        }
    }

    fn simple_key(&mut self) -> Result<String, TomlError> {
        match self.peek() {
            Some('"') => self.basic_string(),
            Some('\'') => self.literal_string(),
            _ => {
                let bare = self.take_while(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
                if bare.is_empty() {
                    return Err(self.error("a key is expected here"));
                }
                Ok(bare)
            }
        }
    }

    fn value(&mut self, key: &[String]) -> Result<(), TomlError> {
        let line = LineNumber::at_index(self.line_index);
        let text = match self.peek() {
            Some('"') if self.starts_with("\"\"\"") => self.multiline_string('"')?,
            Some('\'') if self.starts_with("'''") => self.multiline_string('\'')?,
            Some('"') => self.basic_string()?,
            Some('\'') => self.literal_string()?,
            Some('[') => return self.array(key),
            Some('{') => return self.inline_table(key),
            _ => return self.bare_value(),
        };
        self.entries.push(Entry {
            key: key.to_vec(),
            text,
            line,
        });
        Ok(())
    }

    fn array(&mut self, key: &[String]) -> Result<(), TomlError> {
        self.bump();
        loop {
            self.skip_blank_lines();
            if self.eat(']') {
                return Ok(());
            }
            self.value(key)?;
            self.skip_blank_lines();
            if !self.eat(',') {
                return self.expect(']');
            }
        }
    }

    fn inline_table(&mut self, key: &[String]) -> Result<(), TomlError> {
        self.bump();
        loop {
            self.skip_blank_lines();
            if self.eat('}') {
                return Ok(());
            }
            let mut inner = key.to_vec();
            inner.extend(self.key()?);
            self.expect('=')?;
            self.skip_spaces();
            self.value(&inner)?;
            self.skip_blank_lines();
            if !self.eat(',') {
                return self.expect('}');
            }
        }
    }

    fn bare_value(&mut self) -> Result<(), TomlError> {
        let bare = self.take_while(|c| c.is_ascii_alphanumeric() || "_:+-.".contains(c));
        if bare.is_empty() {
            return Err(self.error("a value is expected here"));
        }
        Ok(())
    }

    fn basic_string(&mut self) -> Result<String, TomlError> {
        let line = LineNumber::at_index(self.line_index);
        self.bump();
        let mut text = String::new();
        loop {
            match self.bump() {
                Some('"') => return Ok(text),
                Some('\\') => text.push(self.escape()?),
                Some('\n') | None => {
                    let problem = "a string is not closed on its line".to_owned();
                    return Err(TomlError { line, problem });
                }
                Some(c) => text.push(c),
            }
        }
    }

    fn literal_string(&mut self) -> Result<String, TomlError> {
        self.bump();
        let text = self.take_while(|c| c != '\'' && c != '\n');
        if self.eat('\'') {
            Ok(text)
        } else {
            Err(self.error("a string is not closed on its line"))
        }
    }

    fn multiline_string(&mut self, quote: char) -> Result<String, TomlError> {
        let fence: String = [quote; 3].iter().collect();
        self.at += 3;
        self.eat('\n');
        let mut text = String::new();
        while !self.starts_with(&fence) {
            match self.bump() {
                Some('\\') if quote == '"' => self.line_ending_backslash_or_escape(&mut text)?,
                Some(c) => text.push(c),
                None => return Err(self.error("a string of several lines is not closed")),
            }
        }
        self.at += 3;
        Ok(text)
    }

    fn line_ending_backslash_or_escape(&mut self, text: &mut String) -> Result<(), TomlError> {
        if self.peek().is_some_and(char::is_whitespace) {
            while self.peek().is_some_and(char::is_whitespace) {
                self.bump();
            }
            return Ok(());
        }
        text.push(self.escape()?);
        Ok(())
    }

    fn escape(&mut self) -> Result<char, TomlError> {
        let escaped = match self.bump() {
            Some('b') => '\u{8}',
            Some('t') => '\t',
            Some('n') => '\n',
            Some('f') => '\u{c}',
            Some('r') => '\r',
            Some('e') => '\u{1b}',
            Some('"') => '"',
            Some('\\') => '\\',
            Some('u') => self.unicode(4)?,
            Some('U') => self.unicode(8)?,
            _ => return Err(self.error("a string holds an escape TOML does not have")),
        };
        Ok(escaped)
    }

    fn unicode(&mut self, digits: usize) -> Result<char, TomlError> {
        let hex: String = self.chars.iter().skip(self.at).take(digits).collect();
        self.at += hex.chars().count();
        u32::from_str_radix(&hex, 16)
            .ok()
            .filter(|_| hex.len() == digits)
            .and_then(char::from_u32)
            .ok_or_else(|| self.error("a string holds a bad unicode escape"))
    }

    fn end_of_line(&mut self) -> Result<(), TomlError> {
        self.skip_spaces();
        if self.eat('#') {
            self.take_while(|c| c != '\n');
        }
        match self.peek() {
            None | Some('\n') => Ok(()),
            Some(_) => Err(self.error("there is more on the line after its value")),
        }
    }

    fn skip_blank_lines(&mut self) {
        loop {
            self.skip_spaces();
            if self.eat('#') {
                self.take_while(|c| c != '\n');
            }
            if !self.eat('\n') {
                return;
            }
        }
    }

    fn skip_spaces(&mut self) {
        self.take_while(|c| c == ' ' || c == '\t' || c == '\r');
    }

    fn expect(&mut self, wanted: char) -> Result<(), TomlError> {
        self.skip_spaces();
        if self.eat(wanted) {
            Ok(())
        } else {
            Err(self.error(&format!("`{wanted}` is expected here")))
        }
    }

    fn take_while(&mut self, accepts: impl Fn(char) -> bool) -> String {
        let mut taken = String::new();
        while let Some(c) = self.peek().filter(|&c| accepts(c)) {
            taken.push(c);
            self.bump();
        }
        taken
    }

    fn eat(&mut self, wanted: char) -> bool {
        let is_next = self.peek() == Some(wanted);
        if is_next {
            self.bump();
        }
        is_next
    }

    fn starts_with(&self, text: &str) -> bool {
        text.chars()
            .enumerate()
            .all(|(i, c)| self.chars.get(self.at + i) == Some(&c))
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let next = self.peek()?;
        self.at += 1;
        if next == '\n' {
            self.line_index += 1;
        }
        Some(next)
    }

    fn error(&self, problem: &str) -> TomlError {
        TomlError {
            line: LineNumber::at_index(self.line_index),
            problem: problem.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
