//! Where a line stands in a file or a message, and how many lines there are.

use std::fmt;
use std::num::NonZeroUsize;

/// A line's number in a file or a message, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LineNumber(NonZeroUsize);

impl LineNumber {
    /// The first line.
    pub const FIRST: Self = Self(NonZeroUsize::MIN);

    /// The number of the line at `index`, counted from 0, as `lines().enumerate()` counts.
    #[must_use]
    pub const fn at_index(index: usize) -> Self {
        Self(NonZeroUsize::MIN.saturating_add(index))
    }

    /// The number, from 1.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0.get()
    }
}

impl fmt::Display for LineNumber {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// A number of lines, such as the lines a commit adds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LineCount(usize);

impl LineCount {
    /// A count of `lines`.
    #[must_use]
    pub const fn new(lines: usize) -> Self {
        Self(lines)
    }

    /// The count.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

impl fmt::Display for LineCount {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

#[cfg(test)]
mod tests;
