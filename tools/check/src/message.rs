//! A commit message read into its parts, as far as the checks read them.

use crate::lines::LineNumber;

/// A line of a message, numbered from 1 for the subject.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    /// Its number in the message.
    pub number: LineNumber,
    /// Its text, without the line break.
    pub text: &'a str,
}

/// A commit message, as far as the checks read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message<'a> {
    /// The first line, empty for an empty message.
    pub subject: Line<'a>,
}

impl<'a> Message<'a> {
    /// Reads a message as git stores it.
    #[must_use]
    pub fn read(text: &'a str) -> Self {
        let subject = text.lines().next().unwrap_or_default();
        Self {
            subject: Line {
                number: LineNumber::FIRST,
                text: subject,
            },
        }
    }
}

#[cfg(test)]
mod tests;
