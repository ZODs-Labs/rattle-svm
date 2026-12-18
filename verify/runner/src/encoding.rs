//! The written forms of the values that JSON has no type for: integers, bytes and keys.

use solana_address::Address;
use std::str::FromStr;

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

pub(crate) fn integer_text(value: u64) -> String {
    value.to_string()
}

pub(crate) fn read_integer(text: &str) -> Option<u64> {
    let is_digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let has_leading_zero = text.len() > 1 && text.starts_with('0');
    if !is_digits || has_leading_zero {
        return None;
    }
    text.parse().ok()
}

/// Bytes as lowercase hex, two digits per byte, as the trace format writes them.
#[must_use]
pub fn bytes_text(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    text
}

pub(crate) fn read_bytes(text: &str) -> Option<Vec<u8>> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    if !rest.is_empty() {
        return None;
    }
    pairs
        .iter()
        .map(|[high, low]| Some((hex_value(*high)? << 4) | hex_value(*low)?))
        .collect()
}

pub(crate) fn key_text(key: &Address) -> String {
    key.to_string()
}

pub(crate) fn read_key(text: &str) -> Option<Address> {
    let key = Address::from_str(text).ok()?;
    (key.to_string() == text).then_some(key)
}

fn hex_value(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";

    /// Verifies RQ-VER-021.
    #[test]
    fn integers_are_written_as_their_decimal_digits() {
        assert_eq!(integer_text(0), "0");
        assert_eq!(integer_text(10), "10");
        assert_eq!(integer_text(u64::MAX), "18446744073709551615");
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn bytes_are_written_as_lowercase_hex_two_digits_each() {
        assert_eq!(bytes_text(&[]), "");
        assert_eq!(bytes_text(&[0x00, 0x0a, 0xff]), "000aff");
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn keys_are_written_in_base58() {
        assert_eq!(
            key_text(&Address::new_from_array([0; 32])),
            "11111111111111111111111111111111"
        );
        assert_eq!(
            key_text(&Address::new_from_array([1; 32])),
            "4vJ9JU1bJJE96FWSJKvHsmmFADCg4gpZQff4P3bkLKi"
        );
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn integers_are_read_only_in_their_one_written_form() {
        assert_eq!(read_integer("18446744073709551615"), Some(u64::MAX));
        assert_eq!(read_integer("0"), Some(0));
        for refused in [
            "",
            "00",
            "01",
            "+1",
            "-1",
            " 1",
            "1.0",
            "1e3",
            "18446744073709551616",
        ] {
            assert_eq!(read_integer(refused), None, "{refused:?}");
        }
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn bytes_are_read_only_as_lowercase_hex_two_digits_each() {
        assert_eq!(read_bytes(""), Some(Vec::new()));
        assert_eq!(read_bytes("000aff"), Some(vec![0x00, 0x0a, 0xff]));
        for refused in ["0", "0A", "fff", "0x00", "gg", " 00"] {
            assert_eq!(read_bytes(refused), None, "{refused:?}");
        }
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn every_byte_value_reads_back_as_written() {
        let every_byte: Vec<u8> = (0..=u8::MAX).collect();
        assert_eq!(read_bytes(&bytes_text(&every_byte)), Some(every_byte));
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn keys_are_read_only_as_the_base58_of_32_bytes() {
        assert_eq!(
            read_key("11111111111111111111111111111111"),
            Some(Address::new_from_array([0; 32]))
        );
        assert_eq!(
            read_key(TOKEN).map(|key| key_text(&key)),
            Some(TOKEN.to_owned())
        );
        for refused in [
            "",
            "1111111111111111111111111111111",
            "111111111111111111111111111111111",
            "0OIl",
        ] {
            assert_eq!(read_key(refused), None, "{refused:?}");
        }
    }
}
