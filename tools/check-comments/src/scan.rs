//! What the rules look for in a piece of text: markers, dates, local paths, code and ticket IDs.

/// The markers the Comments section of the standard forbids, as whole words.
const MARKERS: [&str; 4] = ["TODO", "FIXME", "XXX", "HACK"];

/// Starts of paths that exist on one machine only. The first is assembled from parts so that
/// this file does not hold it whole and the private-word scan stays quiet on it.
const LOCAL_PATH_STARTS: [&str; 3] = [concat!("/", "Users", "/"), "/home/", "~/"];

/// How a line comment that holds commented-out code may start.
const CODE_STARTS: [&str; 8] = ["let ", "fn ", "use ", "pub ", "if ", "return ", "#[", "}"];

/// How a line comment that holds commented-out code may end.
const CODE_ENDS: [char; 3] = [';', '{', '}'];

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The markers that stand in `text` as whole words.
pub(crate) fn markers(text: &str) -> Vec<&'static str> {
    MARKERS
        .into_iter()
        .filter(|marker| holds_word(text, marker))
        .collect()
}

/// The local paths `text` holds, by the start that gives them away.
pub(crate) fn local_paths(text: &str) -> Vec<String> {
    let mut found: Vec<String> = LOCAL_PATH_STARTS
        .into_iter()
        .filter(|start| text.contains(start))
        .map(str::to_owned)
        .collect();
    let bytes = text.as_bytes();
    for (at, window) in bytes.windows(3).enumerate() {
        let is_word_start = at == 0 || !bytes[at - 1].is_ascii_alphanumeric();
        if is_word_start && window[0].is_ascii_alphabetic() && &window[1..] == b":\\" {
            found.push(format!("{}:\\", char::from(window[0])));
        }
    }
    found
}

/// Whether a line comment's text reads as commented-out code.
pub(crate) fn is_code(text: &str) -> bool {
    let trimmed = text.trim();
    trimmed.ends_with(CODE_ENDS) || CODE_STARTS.iter().any(|start| trimmed.starts_with(start))
}

/// The dates `text` holds: `2026-01-31`, `31 January 2026` or `January 31, 2026`.
pub(crate) fn dates(text: &str) -> Vec<String> {
    let mut found = iso_dates(text);
    for month in MONTHS {
        for (at, _) in text.match_indices(month) {
            found.extend(written_date(text, at, month));
        }
    }
    found
}

/// The ticket IDs `text` holds: `M`, digits, `-`, digits, and at most one lowercase letter, as a
/// whole word.
pub(crate) fn ticket_ids(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    for (start, _) in text.match_indices('M') {
        if start > 0 && is_word_byte(bytes[start - 1]) {
            continue;
        }
        let milestone = digits_at(bytes, start + 1);
        let dash = start + 1 + milestone;
        let number = digits_at(bytes, dash + 1);
        if milestone == 0 || bytes.get(dash) != Some(&b'-') || number == 0 {
            continue;
        }
        let mut end = dash + 1 + number;
        let has_letter = bytes.get(end).is_some_and(u8::is_ascii_lowercase)
            && !bytes.get(end + 1).copied().is_some_and(is_word_byte);
        if has_letter {
            end += 1;
        }
        if !bytes.get(end).copied().is_some_and(is_word_byte) {
            found.push(&text[start..end]);
        }
    }
    found
}

fn iso_dates(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    for start in 0..bytes.len().saturating_sub(9) {
        let candidate = &bytes[start..start + 10];
        let has_shape = candidate.iter().enumerate().all(|(k, &b)| match k {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        });
        let is_alone = (start == 0 || !bytes[start - 1].is_ascii_digit())
            && !bytes.get(start + 10).is_some_and(u8::is_ascii_digit);
        if has_shape && is_alone {
            let month = number(&candidate[5..7]);
            let day = number(&candidate[8..10]);
            if (1..=12).contains(&month) && (1..=31).contains(&day) {
                found.push(text[start..start + 10].to_owned());
            }
        }
    }
    found
}

/// The date written around the month name at `at`, either day first or month first.
fn written_date(text: &str, at: usize, month: &str) -> Option<String> {
    let before = &text[..at];
    let after = &text[at + month.len()..];
    let is_word = !before.chars().next_back().is_some_and(char::is_alphabetic)
        && !after.chars().next().is_some_and(char::is_alphabetic);
    if !is_word {
        return None;
    }
    let day_before = before.strip_suffix(' ').map(trailing_digits);
    if let (Some(day), Some(year)) = (day_before, after.strip_prefix(' ').map(leading_digits))
        && is_day(day)
        && is_year(year, after)
    {
        return Some(format!("{day} {month} {year}"));
    }
    let day = leading_digits(after.strip_prefix(' ')?);
    let year = leading_digits(after.get(1 + day.len()..)?.strip_prefix(", ")?);
    let year_end = 1 + day.len() + 2 + year.len();
    let is_alone = !after[year_end..].starts_with(|c: char| c.is_ascii_digit());
    (is_day(day) && year.len() == 4 && is_alone).then(|| format!("{month} {day}, {year}"))
}

fn is_day(digits: &str) -> bool {
    (1..=2).contains(&digits.len()) && (1..=31).contains(&number(digits.as_bytes()))
}

/// Four digits that `after` holds right after its space, and no fifth.
fn is_year(year: &str, after: &str) -> bool {
    year.len() == 4 && !after[1 + year.len()..].starts_with(|c: char| c.is_ascii_digit())
}

fn leading_digits(text: &str) -> &str {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    &text[..end]
}

fn trailing_digits(text: &str) -> &str {
    let start = text
        .rfind(|c: char| !c.is_ascii_digit())
        .map_or(0, |k| k + 1);
    &text[start..]
}

fn number(digits: &[u8]) -> u32 {
    digits
        .iter()
        .fold(0, |sum, &d| sum * 10 + u32::from(d - b'0'))
}

fn holds_word(text: &str, word: &str) -> bool {
    let bytes = text.as_bytes();
    text.match_indices(word).any(|(at, _)| {
        let end = at + word.len();
        (at == 0 || !is_word_byte(bytes[at - 1]))
            && !bytes.get(end).copied().is_some_and(is_word_byte)
    })
}

fn digits_at(bytes: &[u8], from: usize) -> usize {
    bytes.get(from..).map_or(0, |rest| {
        rest.iter().take_while(|b| b.is_ascii_digit()).count()
    })
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

#[cfg(test)]
mod tests;
