//! The written forms of the values that JSON has no type for: integers, bytes and keys.

use solana_address::Address;

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

pub(crate) fn integer_text(value: u64) -> String {
    value.to_string()
}

pub(crate) fn bytes_text(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    text
}

pub(crate) fn key_text(key: &Address) -> String {
    key.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
