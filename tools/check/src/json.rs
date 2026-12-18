//! A reader for JSON, keeping the line of every member of an object: `AnTT` reads its project files
//! as JSON, and so do the checks that judge them.

use crate::lines::LineNumber;

/// A JSON value. Numbers, booleans and null are read and dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    /// An object's members, in order.
    Object(Vec<Member>),
    /// An array's items, in order.
    Array(Vec<Json>),
    /// A string, its escapes read.
    Text(String),
    /// A number, a boolean or null.
    Other,
}

/// A member of an object, with the line its key is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The key, its escapes read.
    pub key: String,
    /// The line the key is on.
    pub line: LineNumber,
    /// The value.
    pub value: Json,
}

/// Why a file could not be read as JSON, and at which line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonError {
    /// Where reading stopped.
    pub line: LineNumber,
    /// What is wrong there.
    pub problem: String,
}

/// Reads a whole JSON document.
///
/// # Errors
/// When the text is not one JSON value, saying what is wrong and on which line.
pub fn read_json(text: &str) -> Result<Json, JsonError> {
    let mut reader = Reader {
        chars: text.chars().collect(),
        at: 0,
        line_index: 0,
    };
    let value = reader.value()?;
    reader.skip_whitespace();
    match reader.peek() {
        None => Ok(value),
        Some(_) => Err(reader.error("there is more after the document's value")),
    }
}

struct Reader {
    chars: Vec<char>,
    at: usize,
    line_index: usize,
}

impl Reader {
    fn value(&mut self) -> Result<Json, JsonError> {
        self.skip_whitespace();
        match self.peek() {
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some('"') => Ok(Json::Text(self.string()?)),
            Some(c) if c == '-' || c.is_ascii_alphanumeric() => self.scalar(),
            _ => Err(self.error("a value is expected here")),
        }
    }

    fn object(&mut self) -> Result<Json, JsonError> {
        self.bump();
        let mut members = Vec::new();
        self.skip_whitespace();
        if self.eat('}') {
            return Ok(Json::Object(members));
        }
        loop {
            self.skip_whitespace();
            let line = LineNumber::at_index(self.line_index);
            if self.peek() != Some('"') {
                return Err(self.error("a key in quotes is expected here"));
            }
            let key = self.string()?;
            self.expect(':')?;
            let value = self.value()?;
            members.push(Member { key, line, value });
            if !self.next_item('}')? {
                return Ok(Json::Object(members));
            }
        }
    }

    fn array(&mut self) -> Result<Json, JsonError> {
        self.bump();
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.eat(']') {
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.value()?);
            if !self.next_item(']')? {
                return Ok(Json::Array(items));
            }
        }
    }

    /// Reads `,` or `close`: true when another item follows.
    fn next_item(&mut self, close: char) -> Result<bool, JsonError> {
        self.skip_whitespace();
        if self.eat(',') {
            return Ok(true);
        }
        self.expect(close)?;
        Ok(false)
    }

    fn scalar(&mut self) -> Result<Json, JsonError> {
        let start = self.at;
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
        {
            self.bump();
        }
        let word: String = self.chars[start..self.at].iter().collect();
        let is_number = word.parse::<f64>().is_ok() && !word.starts_with('+');
        if is_number || ["true", "false", "null"].contains(&word.as_str()) {
            Ok(Json::Other)
        } else {
            Err(self.error(&format!("`{word}` is not a JSON value")))
        }
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.bump();
        let mut text = String::new();
        loop {
            match self.bump() {
                Some('"') => return Ok(text),
                Some('\\') => text.push(self.escape()?),
                Some(c) if u32::from(c) < 0x20 => {
                    return Err(self.error("a string holds a control character"));
                }
                Some(c) => text.push(c),
                None => return Err(self.error("a string is not closed")),
            }
        }
    }

    fn escape(&mut self) -> Result<char, JsonError> {
        let escaped = match self.bump() {
            Some('"') => '"',
            Some('\\') => '\\',
            Some('/') => '/',
            Some('b') => '\u{8}',
            Some('f') => '\u{c}',
            Some('n') => '\n',
            Some('r') => '\r',
            Some('t') => '\t',
            Some('u') => self.unicode()?,
            _ => return Err(self.error("a string holds an escape JSON does not have")),
        };
        Ok(escaped)
    }

    fn unicode(&mut self) -> Result<char, JsonError> {
        let first = self.hex4()?;
        let code = if (0xD800..0xDC00).contains(&first) {
            if !(self.eat('\\') && self.eat('u')) {
                return Err(self.error("a string holds half of a surrogate pair"));
            }
            let second = self.hex4()?;
            if !(0xDC00..0xE000).contains(&second) {
                return Err(self.error("a string holds half of a surrogate pair"));
            }
            0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
        } else {
            first
        };
        char::from_u32(code).ok_or_else(|| self.error("a string holds a bad unicode escape"))
    }

    fn hex4(&mut self) -> Result<u32, JsonError> {
        let digits: String = self.chars.iter().skip(self.at).take(4).collect();
        let is_hex = digits.len() == 4 && digits.chars().all(|c| c.is_ascii_hexdigit());
        if !is_hex {
            return Err(self.error("a string holds a bad unicode escape"));
        }
        self.at += 4;
        u32::from_str_radix(&digits, 16)
            .map_err(|_| self.error("a string holds a bad unicode escape"))
    }

    fn expect(&mut self, wanted: char) -> Result<(), JsonError> {
        self.skip_whitespace();
        if self.eat(wanted) {
            Ok(())
        } else {
            Err(self.error(&format!("`{wanted}` is expected here")))
        }
    }

    fn skip_whitespace(&mut self) {
        while self
            .peek()
            .is_some_and(|c| matches!(c, ' ' | '\t' | '\n' | '\r'))
        {
            self.bump();
        }
    }

    fn eat(&mut self, wanted: char) -> bool {
        let is_next = self.peek() == Some(wanted);
        if is_next {
            self.bump();
        }
        is_next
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

    fn error(&self, problem: &str) -> JsonError {
        JsonError {
            line: LineNumber::at_index(self.line_index),
            problem: problem.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
