//! The IDs that the assurance records, test doc lines and commit trailers use, in their exact forms.

use std::fmt;

/// What an ID names, and so which form it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IdKind {
    /// `RQ-<AREA>-<NNN>`, AREA one of `PLAT`, `COMP`, `LIB`, `VER`.
    Requirement,
    /// `HZ-<n>`, from 1.
    Hazard,
    /// `ADR-<NNNN>`.
    Adr,
    /// `DEV-<NNN>`, from 001.
    Deviation,
    /// `NC-<NNN>`, from 001.
    Nonconformance,
}

/// The areas a requirement ID may name.
pub const REQUIREMENT_AREAS: [&str; 4] = ["PLAT", "COMP", "LIB", "VER"];

/// An ID in its exact form.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id {
    kind: IdKind,
    text: String,
}

impl Id {
    /// Reads an ID of the given kind, refusing any other form.
    #[must_use]
    pub fn parse(text: &str, kind: IdKind) -> Option<Self> {
        let is_valid = match kind {
            IdKind::Requirement => is_requirement(text),
            IdKind::Hazard => text.strip_prefix("HZ-").is_some_and(is_number_from_one),
            IdKind::Adr => text.strip_prefix("ADR-").is_some_and(|n| is_counter(n, 4)),
            IdKind::Deviation => text.strip_prefix("DEV-").is_some_and(|n| is_counter(n, 3)),
            IdKind::Nonconformance => text.strip_prefix("NC-").is_some_and(|n| is_counter(n, 3)),
        };
        is_valid.then(|| Self {
            kind,
            text: text.to_owned(),
        })
    }

    /// What the ID names.
    #[must_use]
    pub fn kind(&self) -> IdKind {
        self.kind
    }

    /// The ID as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The digits of an ADR ID, as its file name starts.
    #[must_use]
    pub fn number(&self) -> &str {
        self.text.rsplit('-').next().unwrap_or_default()
    }
}

impl fmt::Display for Id {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

/// Why a list of IDs was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListError {
    /// The list is empty.
    Empty,
    /// This part is not an ID of the kind asked for, or is not separated by `, `.
    NotAnId(String),
    /// This ID appears twice.
    Repeated(String),
}

/// Reads IDs of one kind separated by `, `, such as `HZ-1, HZ-6`.
///
/// # Errors
/// When the list is empty, a part is not such an ID, or an ID repeats.
pub fn parse_list(text: &str, kind: IdKind) -> Result<Vec<Id>, ListError> {
    if text.is_empty() {
        return Err(ListError::Empty);
    }
    let mut ids: Vec<Id> = Vec::new();
    for part in text.split(", ") {
        let id = Id::parse(part, kind).ok_or_else(|| ListError::NotAnId(part.to_owned()))?;
        if ids.contains(&id) {
            return Err(ListError::Repeated(part.to_owned()));
        }
        ids.push(id);
    }
    Ok(ids)
}

/// Every word in `text` that starts like a requirement ID, `RQ-` then letters, `-` and digits, well
/// formed or not, so that a malformed one is caught too.
#[must_use]
pub fn requirement_mentions(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut mentions = Vec::new();
    let mut from = 0;
    while let Some(offset) = text[from..].find("RQ-") {
        let start = from + offset;
        from = start + 3;
        let is_word_start = start == 0 || !is_word_byte(bytes[start - 1]);
        let letters = count_while(&bytes[from..], |b| b.is_ascii_uppercase());
        let after_letters = from + letters;
        if !is_word_start || letters == 0 || bytes.get(after_letters) != Some(&b'-') {
            continue;
        }
        let digits = count_while(&bytes[after_letters + 1..], |b| b.is_ascii_digit());
        let end = after_letters + 1 + digits;
        if digits > 0 && bytes.get(end).is_none_or(|&b| !is_word_byte(b)) {
            mentions.push(&text[start..end]);
            from = end;
        }
    }
    mentions
}

/// The requirements a `Verifies` doc line names, given the line's text after its comment marker:
/// `Verifies RQ-<AREA>-<NNN>.` or `Verifies RQ-<AREA>-<NNN>, RQ-<AREA>-<NNN>.` None for any other text.
#[must_use]
pub fn parse_verifies(text: &str) -> Option<Vec<Id>> {
    let list = text.trim().strip_prefix("Verifies ")?.strip_suffix('.')?;
    parse_list(list, IdKind::Requirement).ok()
}

fn is_requirement(text: &str) -> bool {
    let mut parts = text.splitn(3, '-');
    let (Some("RQ"), Some(area), Some(number)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    REQUIREMENT_AREAS.contains(&area) && is_counter(number, 3)
}

/// Exactly `width` digits, not all zero.
fn is_counter(text: &str, width: usize) -> bool {
    text.len() == width
        && text.bytes().all(|b| b.is_ascii_digit())
        && text.bytes().any(|b| b != b'0')
}

/// A decimal number from 1, with no leading zero.
fn is_number_from_one(text: &str) -> bool {
    !text.is_empty() && !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn count_while(bytes: &[u8], accepts: impl Fn(u8) -> bool) -> usize {
    bytes.iter().take_while(|&&b| accepts(b)).count()
}

#[cfg(test)]
mod tests;
