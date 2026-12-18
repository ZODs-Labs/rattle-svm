//! What the rules look for in a piece of text: ticket IDs.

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
