//! A commit message read into its parts: the subject, the paragraphs after it, and the trailers.

use crate::ids::IdKind;
use crate::lines::{LineCount, LineNumber};

/// A line of a message, numbered from 1 for the subject.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    /// Its number in the message.
    pub number: LineNumber,
    /// Its text, without the line break.
    pub text: &'a str,
}

/// A commit message split at its blank lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message<'a> {
    /// The first line, empty for an empty message.
    pub subject: Line<'a>,
    /// How many blank lines stand between the subject and the next paragraph.
    pub blank_lines_after_subject: LineCount,
    /// The paragraphs after the subject, in order, the trailer block included.
    pub paragraphs: Vec<Vec<Line<'a>>>,
}

impl<'a> Message<'a> {
    /// Reads a message as git stores it.
    #[must_use]
    pub fn read(text: &'a str) -> Self {
        let mut lines = text.lines().enumerate().map(|(index, text)| Line {
            number: LineNumber::at_index(index),
            text,
        });
        let subject = lines.next().unwrap_or(Line {
            number: LineNumber::FIRST,
            text: "",
        });
        let rest: Vec<Line<'a>> = lines.collect();
        let blank_lines_after_subject =
            LineCount::new(rest.iter().take_while(|line| is_blank(line)).count());
        let mut paragraphs: Vec<Vec<Line<'a>>> = Vec::new();
        let mut current: Vec<Line<'a>> = Vec::new();
        for line in rest {
            if is_blank(&line) {
                paragraphs.extend((!current.is_empty()).then(|| std::mem::take(&mut current)));
            } else {
                current.push(line);
            }
        }
        paragraphs.extend((!current.is_empty()).then_some(current));
        Self {
            subject,
            blank_lines_after_subject,
            paragraphs,
        }
    }

    /// The last paragraph, when every line of it has the shape `Key: value`.
    #[must_use]
    pub fn trailer_block(&self) -> Option<&[Line<'a>]> {
        let last = self.paragraphs.last()?;
        last.iter()
            .all(|line| split_trailer(line.text).is_some())
            .then_some(last.as_slice())
    }

    /// The paragraphs that are not the trailer block.
    #[must_use]
    pub fn body(&self) -> &[Vec<Line<'a>>] {
        let trailer_paragraphs = usize::from(self.trailer_block().is_some());
        &self.paragraphs[..self.paragraphs.len() - trailer_paragraphs]
    }

    /// The trailers of the trailer block, in order.
    #[must_use]
    pub fn trailers(&self) -> Vec<Trailer<'a>> {
        self.trailer_block()
            .unwrap_or_default()
            .iter()
            .filter_map(|line| {
                let (key, value) = split_trailer(line.text)?;
                Some(Trailer {
                    key,
                    value,
                    line: line.number,
                })
            })
            .collect()
    }
}

/// One `Key: value` line of the trailer block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trailer<'a> {
    /// The key, as written.
    pub key: &'a str,
    /// Everything after `: `.
    pub value: &'a str,
    /// The line's number in the message.
    pub line: LineNumber,
}

/// The trailer keys a commit may carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrailerKey {
    /// `Req`: requirement IDs.
    Req,
    /// `Hazard`: hazard IDs.
    Hazard,
    /// `Verified`: paths in the commit's tree.
    Verified,
    /// `ADR`: ADR IDs.
    Adr,
    /// `Deviation`: deviation IDs.
    Deviation,
}

impl TrailerKey {
    /// Every key, in the order the standard lists them.
    pub const ALL: [Self; 5] = [
        Self::Req,
        Self::Hazard,
        Self::Verified,
        Self::Adr,
        Self::Deviation,
    ];

    /// The key a trailer names, if it is one of ours. Case matters.
    #[must_use]
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.name() == key)
    }

    /// The key as written in a message.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Req => "Req",
            Self::Hazard => "Hazard",
            Self::Verified => "Verified",
            Self::Adr => "ADR",
            Self::Deviation => "Deviation",
        }
    }

    /// The kind of ID the key's values are, or None for `Verified`, whose values are paths.
    #[must_use]
    pub const fn id_kind(self) -> Option<IdKind> {
        match self {
            Self::Req => Some(IdKind::Requirement),
            Self::Hazard => Some(IdKind::Hazard),
            Self::Verified => None,
            Self::Adr => Some(IdKind::Adr),
            Self::Deviation => Some(IdKind::Deviation),
        }
    }
}

/// Splits a line of the shape `Key: value`, the key a letter then letters, digits or `-`, the
/// value not empty.
#[must_use]
pub fn split_trailer(text: &str) -> Option<(&str, &str)> {
    let (key, value) = text.split_once(": ")?;
    let mut characters = key.chars();
    let starts_with_letter = characters.next().is_some_and(|c| c.is_ascii_alphabetic());
    let is_key = starts_with_letter && characters.all(|c| c.is_ascii_alphanumeric() || c == '-');
    (is_key && !value.trim().is_empty()).then_some((key, value))
}

fn is_blank(line: &Line<'_>) -> bool {
    line.text.trim().is_empty()
}

#[cfg(test)]
mod tests;
