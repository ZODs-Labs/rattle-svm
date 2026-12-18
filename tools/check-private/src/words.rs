//! The private-word list, and where its words occur in a text.

use std::ops::Range;

use check::LineNumber;

/// The words of the list, each with the line of the list it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordList {
    words: Vec<Word>,
}

/// An entry of the list in lowercase, cut where its runs of letters and digits meet other
/// characters. A text holds it where it holds the runs in order with any run of other characters,
/// line breaks included, between each two, and the entry's own marks before and after them.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Word {
    /// The marks before the first run, with that run; the whole entry if it has no run.
    lead: String,
    /// The runs after the first.
    rest: Vec<String>,
    /// The marks after the last run.
    tail: String,
    line: LineNumber,
}

/// The list holds no word, only comments and blank lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoWords;

/// Where a word of the list starts in a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Occurrence {
    /// The line of the text that it starts on.
    pub line: LineNumber,
    /// The word's line in the list.
    pub word: LineNumber,
}

impl WordList {
    /// Reads the list: one entry per line, trimmed; lines that start with `#` and blank lines are ignored.
    ///
    /// # Errors
    /// When no line holds a word.
    pub fn parse(text: &str) -> Result<Self, NoWords> {
        let words: Vec<Word> = (text.lines().enumerate())
            .map(|(index, line)| (LineNumber::at_index(index), line.trim()))
            .filter(|(_, entry)| !entry.is_empty() && !entry.starts_with('#'))
            .map(|(line, entry)| Word::of(&lowercase(entry), line))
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
        let lowered = lowercase(text);
        (self.words.iter())
            .filter(|word| !word.occurrences(&lowered).is_empty())
            .map(|word| word.line)
            .collect()
    }

    /// Each line of `text` that a word of the list starts on, with the word, in order and once each.
    #[must_use]
    pub fn occurrences_in(&self, text: &str) -> Vec<Occurrence> {
        let lowered = lowercase(text);
        let breaks: Vec<usize> = lowered.match_indices('\n').map(|(at, _)| at).collect();
        let mut found = Vec::new();
        for word in &self.words {
            for span in word.occurrences(&lowered) {
                let line = LineNumber::at_index(breaks.partition_point(|&at| at < span.start));
                found.push(Occurrence {
                    line,
                    word: word.line,
                });
            }
        }
        found.sort();
        found.dedup();
        found
    }

    /// `text` with each occurrence of a word replaced by `[word N]`, N its line in the list.
    #[must_use]
    pub fn mask(&self, text: &str) -> String {
        let lowered = Lowered::of(text);
        let mut spans: Vec<(Range<usize>, LineNumber)> = Vec::new();
        for word in &self.words {
            for found in word.occurrences(&lowered.text) {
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

impl Word {
    fn of(entry: &str, line: LineNumber) -> Self {
        let mut runs = entry
            .split(|c: char| !c.is_alphanumeric())
            .filter(|run| !run.is_empty());
        let Some(first) = runs.next() else {
            return Self {
                lead: entry.to_owned(),
                rest: Vec::new(),
                tail: String::new(),
                line,
            };
        };
        let lead_end = entry
            .find(char::is_alphanumeric)
            .map_or(entry.len(), |at| at + first.len());
        let tail_start = entry
            .rfind(char::is_alphanumeric)
            .and_then(|at| entry[at..].chars().next().map(|last| at + last.len_utf8()))
            .unwrap_or(entry.len());
        Self {
            lead: entry[..lead_end].to_owned(),
            rest: runs.map(str::to_owned).collect(),
            tail: entry[tail_start..].to_owned(),
            line,
        }
    }

    /// Every place the word occurs in `text`, a text in lowercase, with no letter or digit just
    /// before or after it, overlapping places included.
    fn occurrences(&self, text: &str) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        let Some(first) = self.lead.chars().next() else {
            return found;
        };
        let mut from = 0;
        while let Some(offset) = text[from..].find(&self.lead) {
            let start = from + offset;
            let is_alone_before = !text[..start]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
            let end = self.end_after_lead(text, start + self.lead.len());
            if let Some(end) = end.filter(|_| is_alone_before) {
                found.push(start..end);
            }
            from = start + first.len_utf8();
        }
        found
    }

    /// Where the word ends, if `text` holds the rest of it from `at`, just after its lead, with no
    /// letter or digit just after it.
    fn end_after_lead(&self, text: &str, at: usize) -> Option<usize> {
        let mut at = at;
        for run in &self.rest {
            let gap = text[at..].find(char::is_alphanumeric)?;
            if gap == 0 || !text[at + gap..].starts_with(run.as_str()) {
                return None;
            }
            at += gap + run.len();
        }
        if !text[at..].starts_with(self.tail.as_str()) {
            return None;
        }
        at += self.tail.len();
        let is_alone_after = !text[at..].chars().next().is_some_and(char::is_alphanumeric);
        is_alone_after.then_some(at)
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

/// `text` in lowercase, one character at a time, as [`Lowered`] holds it.
fn lowercase(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).collect()
}

#[cfg(test)]
mod tests;
