//! The private-word list, and where its words occur in a text.

use std::ops::Range;

use check::LineNumber;

/// The words of the list, each with the line of the list it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordList {
    words: Vec<Word>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Word {
    lowered: String,
    line: LineNumber,
}

/// The list holds no word, only comments and blank lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoWords;

impl WordList {
    /// Reads the list: one entry per line, trimmed; lines that start with `#` and blank lines are ignored.
    ///
    /// # Errors
    /// When no line holds a word.
    pub fn parse(text: &str) -> Result<Self, NoWords> {
        let words: Vec<Word> = (text.lines().enumerate())
            .map(|(index, line)| (LineNumber::at_index(index), line.trim()))
            .filter(|(_, entry)| !entry.is_empty() && !entry.starts_with('#'))
            .map(|(line, entry)| Word {
                lowered: entry.chars().flat_map(char::to_lowercase).collect(),
                line,
            })
            .collect();
        if words.is_empty() {
            Err(NoWords)
        } else {
            Ok(Self { words })
        }
    }

    /// The list's line numbers of the words that occur in `text`, in order.
    #[must_use]
    pub fn found_in(&self, text: &str) -> Vec<LineNumber> {
        let lowered = Lowered::of(text);
        (self.words.iter())
            .filter(|word| !occurrences(&lowered.text, &word.lowered).is_empty())
            .map(|word| word.line)
            .collect()
    }

    /// `text` with each occurrence of a word replaced by `[word N]`, N its line in the list.
    #[must_use]
    pub fn mask(&self, text: &str) -> String {
        let lowered = Lowered::of(text);
        let mut spans: Vec<(Range<usize>, LineNumber)> = Vec::new();
        for word in &self.words {
            for found in occurrences(&lowered.text, &word.lowered) {
                let span = lowered.origin[found.start]..lowered.origin[found.end];
                if !spans
                    .iter()
                    .any(|(taken, _)| taken.start < span.end && span.start < taken.end)
                {
                    spans.push((span, word.line));
                }
            }
        }
        spans.sort_by_key(|(span, _)| span.start);
        let mut masked = String::new();
        let mut from = 0;
        for (span, line) in spans {
            masked.push_str(&text[from..span.start]);
            masked.push_str("[word ");
            masked.push_str(&line.to_string());
            masked.push(']');
            from = span.end;
        }
        masked.push_str(&text[from..]);
        masked
    }
}

/// A text in lowercase, one character at a time, with the byte of the original text that each of its bytes comes from.
struct Lowered {
    text: String,
    origin: Vec<usize>,
}

impl Lowered {
    fn of(text: &str) -> Self {
        let mut lowered = Self {
            text: String::new(),
            origin: Vec::new(),
        };
        for (offset, original) in text.char_indices() {
            for lower in original.to_lowercase() {
                lowered.text.push(lower);
                lowered.origin.resize(lowered.text.len(), offset);
            }
        }
        lowered.origin.push(text.len());
        lowered
    }
}

/// Every place `word` occurs in `text` with no letter or digit just before or after it,
/// overlapping places included.
fn occurrences(text: &str, word: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let Some(first) = word.chars().next() else {
        return found;
    };
    let mut from = 0;
    while let Some(offset) = text[from..].find(word) {
        let start = from + offset;
        let end = start + word.len();
        let is_alone = !text[..start]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
            && !text[end..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric);
        if is_alone {
            found.push(start..end);
        }
        from = start + first.len_utf8();
    }
    found
}

#[cfg(test)]
mod tests;
