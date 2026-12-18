//! Protobuf's wire format: the fields of one message, read from its bytes, with nothing assumed about
//! the schema. Decoded by hand, as ADR-0007 decides.

use std::fmt;

/// The highest field number the format allows, 2^29 - 1.
const MOST_FIELD_NUMBER: u64 = (1 << 29) - 1;
/// A varint carries 7 bits per byte, so 64 bits need at most 10 bytes.
const MOST_VARINT_BYTES: usize = 10;

/// One field of a message, as the wire format gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Field<'a> {
    pub(crate) number: u32,
    pub(crate) value: Value<'a>,
    /// Where the field's tag starts, counted from the start of the vector.
    pub(crate) at: usize,
}

/// A field's value, by its wire type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Value<'a> {
    Varint(u64),
    Fixed64(u64),
    /// Length-delimited bytes, and where they start, counted from the start of the vector.
    Bytes {
        bytes: &'a [u8],
        at: usize,
    },
    /// Four bytes, which no field of the pinned schema uses, so their value is not kept.
    Fixed32,
}

/// Why bytes are not a message in the wire format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireError {
    /// The bytes end before the field, or the varint, that starts at `at` is complete.
    Truncated {
        /// Where the field or varint starts, counted from the vector's first byte.
        at: usize,
    },
    /// The varint at `at` runs past 10 bytes or past 64 bits.
    VarintTooLong {
        /// Where the varint starts.
        at: usize,
    },
    /// The tag at `at` gives a wire type that is not one of 0, 1, 2 and 5. Groups, 3 and 4, are
    /// deprecated, and no message of the pinned schema uses them.
    UnsupportedWireType {
        /// Where the field starts.
        at: usize,
        /// The wire type its tag gives.
        wire_type: u8,
    },
    /// The tag at `at` gives field number 0, or one above 2^29 - 1.
    BadFieldNumber {
        /// Where the field starts.
        at: usize,
    },
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated { at } => {
                write!(
                    f,
                    "the bytes end before the field or varint at byte {at} is complete"
                )
            }
            Self::VarintTooLong { at } => {
                write!(f, "the varint at byte {at} runs past 10 bytes or 64 bits")
            }
            Self::UnsupportedWireType { at, wire_type } => {
                write!(
                    f,
                    "the field at byte {at} has wire type {wire_type}, which no vector uses"
                )
            }
            Self::BadFieldNumber { at } => {
                write!(
                    f,
                    "the field at byte {at} has a number outside 1 to 2^29 - 1"
                )
            }
        }
    }
}

/// The fields of the message in `bytes`, in the order they appear. `start` is where `bytes` begins
/// in the vector, so that every offset counts from the vector's first byte.
pub(crate) fn fields(bytes: &[u8], start: usize) -> Result<Vec<Field<'_>>, WireError> {
    let mut found = Vec::new();
    let mut position = 0;
    while position < bytes.len() {
        let (field, next) = field_at(bytes, position, start)?;
        found.push(field);
        position = next;
    }
    Ok(found)
}

fn field_at(bytes: &[u8], position: usize, start: usize) -> Result<(Field<'_>, usize), WireError> {
    let at = start + position;
    let (tag, after_tag) = varint_at(bytes, position, start)?;
    let number = tag >> 3;
    if number == 0 || number > MOST_FIELD_NUMBER {
        return Err(WireError::BadFieldNumber { at });
    }
    let wire_type = u8::try_from(tag & 7).map_err(|_| WireError::BadFieldNumber { at })?;
    let (value, next) = match wire_type {
        0 => {
            varint_at(bytes, after_tag, start).map(|(value, next)| (Value::Varint(value), next))?
        }
        1 => fixed_at::<8>(bytes, after_tag, at)
            .map(|(raw, next)| (Value::Fixed64(u64::from_le_bytes(raw)), next))?,
        2 => length_delimited_at(bytes, after_tag, start, at)?,
        5 => fixed_at::<4>(bytes, after_tag, at).map(|(_, next)| (Value::Fixed32, next))?,
        _ => return Err(WireError::UnsupportedWireType { at, wire_type }),
    };
    let number = u32::try_from(number).map_err(|_| WireError::BadFieldNumber { at })?;
    Ok((Field { number, value, at }, next))
}

fn varint_at(bytes: &[u8], position: usize, start: usize) -> Result<(u64, usize), WireError> {
    let at = start + position;
    let mut value = 0_u64;
    for (count, byte) in bytes
        .iter()
        .skip(position)
        .take(MOST_VARINT_BYTES)
        .enumerate()
    {
        let low_bits = u64::from(byte & 0x7f);
        if count == MOST_VARINT_BYTES - 1 && low_bits > 1 {
            return Err(WireError::VarintTooLong { at });
        }
        value |= low_bits << (7 * count);
        if byte & 0x80 == 0 {
            return Ok((value, position + count + 1));
        }
    }
    if bytes.len() - position >= MOST_VARINT_BYTES {
        Err(WireError::VarintTooLong { at })
    } else {
        Err(WireError::Truncated { at })
    }
}

fn fixed_at<const N: usize>(
    bytes: &[u8],
    position: usize,
    field_at: usize,
) -> Result<([u8; N], usize), WireError> {
    let raw = position
        .checked_add(N)
        .and_then(|end| bytes.get(position..end))
        .and_then(|raw| raw.try_into().ok())
        .ok_or(WireError::Truncated { at: field_at })?;
    Ok((raw, position + N))
}

fn length_delimited_at(
    bytes: &[u8],
    position: usize,
    start: usize,
    field_at: usize,
) -> Result<(Value<'_>, usize), WireError> {
    let (length, after_length) = varint_at(bytes, position, start)?;
    let end = usize::try_from(length)
        .ok()
        .and_then(|length| after_length.checked_add(length))
        .ok_or(WireError::Truncated { at: field_at })?;
    let payload = bytes
        .get(after_length..end)
        .ok_or(WireError::Truncated { at: field_at })?;
    let value = Value::Bytes {
        bytes: payload,
        at: start + after_length,
    };
    Ok((value, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies RQ-VER-025.
    #[test]
    fn reads_each_wire_type_with_its_offset() {
        let bytes = [
            0x08, 0x96, 0x01, // field 1, varint 150
            0x11, 1, 0, 0, 0, 0, 0, 0, 0x80, // field 2, fixed64
            0x1a, 0x02, 0xaa, 0xbb, // field 3, two bytes
            0x25, 4, 3, 2, 1, // field 4, fixed32
        ];
        let found = fields(&bytes, 100).unwrap();
        assert_eq!(
            found,
            vec![
                Field {
                    number: 1,
                    value: Value::Varint(150),
                    at: 100
                },
                Field {
                    number: 2,
                    value: Value::Fixed64(0x8000_0000_0000_0001),
                    at: 103
                },
                Field {
                    number: 3,
                    value: Value::Bytes {
                        bytes: &[0xaa, 0xbb],
                        at: 114
                    },
                    at: 112
                },
                Field {
                    number: 4,
                    value: Value::Fixed32,
                    at: 116
                },
            ]
        );
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn reads_no_fields_from_no_bytes() {
        assert_eq!(fields(&[], 0), Ok(vec![]));
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn reads_the_largest_varint_and_refuses_one_bit_more() {
        let mut most = vec![0x08];
        most.extend([0xff; 9]);
        most.push(0x01);
        assert_eq!(fields(&most, 0).unwrap()[0].value, Value::Varint(u64::MAX));
        let mut over = most.clone();
        over[10] = 0x02;
        assert_eq!(fields(&over, 0), Err(WireError::VarintTooLong { at: 1 }));
        let mut eleven = vec![0x08];
        eleven.extend([0x80; 10]);
        eleven.push(0x00);
        assert_eq!(fields(&eleven, 0), Err(WireError::VarintTooLong { at: 1 }));
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_bytes_that_end_inside_a_field() {
        assert_eq!(fields(&[0x08], 7), Err(WireError::Truncated { at: 8 }));
        assert_eq!(
            fields(&[0x08, 0x80], 0),
            Err(WireError::Truncated { at: 1 })
        );
        assert_eq!(
            fields(&[0x11, 0, 0, 0], 0),
            Err(WireError::Truncated { at: 0 })
        );
        assert_eq!(
            fields(&[0x1a, 0x03, 0, 0], 0),
            Err(WireError::Truncated { at: 0 })
        );
        assert_eq!(
            fields(&[0x25, 0, 0], 0),
            Err(WireError::Truncated { at: 0 })
        );
        let huge_length = [
            0x1a, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01,
        ];
        assert_eq!(fields(&huge_length, 0), Err(WireError::Truncated { at: 0 }));
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_groups_and_undefined_wire_types() {
        for wire_type in [3_u8, 4, 6, 7] {
            let bytes = [0x08 | wire_type, 0];
            let expected = WireError::UnsupportedWireType { at: 0, wire_type };
            assert_eq!(fields(&bytes, 0), Err(expected));
        }
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_field_number_zero_and_numbers_past_the_limit() {
        assert_eq!(
            fields(&[0x00, 0x00], 0),
            Err(WireError::BadFieldNumber { at: 0 })
        );
        let past = [0x80, 0x80, 0x80, 0x80, 0x10, 0x00];
        assert_eq!(fields(&past, 0), Err(WireError::BadFieldNumber { at: 0 }));
        let most = [0xf8, 0xff, 0xff, 0xff, 0x0f, 0x00];
        assert_eq!(fields(&most, 0).unwrap()[0].number, (1 << 29) - 1);
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn says_where_and_what_went_wrong() {
        let error = WireError::UnsupportedWireType {
            at: 12,
            wire_type: 3,
        };
        assert_eq!(
            error.to_string(),
            "the field at byte 12 has wire type 3, which no vector uses"
        );
        assert_eq!(
            WireError::Truncated { at: 4 }.to_string(),
            "the bytes end before the field or varint at byte 4 is complete"
        );
    }
}
