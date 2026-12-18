//! Gives a runtime's error the shape that the trace format writes (`docs/seams/trace.md`, result).

use crate::trace::{ErrorValue, Fields, NamedField};
use serde::ser::{
    self, Impossible, Serialize, SerializeStructVariant, SerializeTupleVariant, Serializer,
};
use solana_address::Address;
use std::fmt;

/// The field that counts in the transaction's keys, whose order the runner chose; the trace names the key instead.
const ACCOUNT_INDEX: &str = "account_index";

/// Why a runtime error has no shape in the trace format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unrepresentable {
    /// The error holds a kind of value that the trace format has no form for.
    Kind(&'static str),
    /// An `account_index` field counts past the transaction's keys.
    AccountIndex(u64),
    /// The error's own serialization failed.
    Custom(String),
}

/// The shape of `error`, such as the runtime's `TransactionError`, as the trace format writes it:
/// Serde's externally tagged form, with each `account_index` field written as `account`, the key
/// of `keys` it counts to.
///
/// # Errors
/// [`Unrepresentable`] when the error holds a kind of value that the trace format has no form for,
/// or an `account_index` past `keys`.
pub fn error_value<E: Serialize + ?Sized>(
    error: &E,
    keys: &[Address],
) -> Result<ErrorValue, Unrepresentable> {
    error.serialize(Shape { keys })
}

#[derive(Clone, Copy)]
struct Shape<'k> {
    keys: &'k [Address],
}

struct TupleVariant<'k> {
    shape: Shape<'k>,
    name: &'static str,
    fields: Vec<ErrorValue>,
}

struct StructVariant<'k> {
    shape: Shape<'k>,
    name: &'static str,
    fields: Vec<NamedField>,
}

type Refused = Impossible<ErrorValue, Unrepresentable>;

fn variant(name: &'static str, fields: Fields) -> ErrorValue {
    ErrorValue::Variant { name, fields }
}

impl Shape<'_> {
    fn key_at(self, index: &ErrorValue) -> Result<ErrorValue, Unrepresentable> {
        let ErrorValue::Integer(index) = *index else {
            return Err(Unrepresentable::Kind(
                "an account index that is not an integer",
            ));
        };
        let key = usize::try_from(index)
            .ok()
            .and_then(|position| self.keys.get(position));
        key.map(|key| ErrorValue::Key(*key))
            .ok_or(Unrepresentable::AccountIndex(index))
    }
}

impl<'k> Serializer for Shape<'k> {
    type Ok = ErrorValue;
    type Error = Unrepresentable;
    type SerializeSeq = Refused;
    type SerializeTuple = Refused;
    type SerializeTupleStruct = Refused;
    type SerializeTupleVariant = TupleVariant<'k>;
    type SerializeMap = Refused;
    type SerializeStruct = Refused;
    type SerializeStructVariant = StructVariant<'k>;

    fn serialize_u8(self, value: u8) -> Result<ErrorValue, Unrepresentable> {
        Ok(ErrorValue::Integer(u64::from(value)))
    }

    fn serialize_u16(self, value: u16) -> Result<ErrorValue, Unrepresentable> {
        Ok(ErrorValue::Integer(u64::from(value)))
    }

    fn serialize_u32(self, value: u32) -> Result<ErrorValue, Unrepresentable> {
        Ok(ErrorValue::Integer(u64::from(value)))
    }

    fn serialize_u64(self, value: u64) -> Result<ErrorValue, Unrepresentable> {
        Ok(ErrorValue::Integer(value))
    }

    fn serialize_unit_variant(
        self,
        _enum: &'static str,
        _index: u32,
        name: &'static str,
    ) -> Result<ErrorValue, Unrepresentable> {
        Ok(variant(name, Fields::Unit))
    }

    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _enum: &'static str,
        _index: u32,
        name: &'static str,
        value: &T,
    ) -> Result<ErrorValue, Unrepresentable> {
        Ok(variant(
            name,
            Fields::Newtype(Box::new(value.serialize(self)?)),
        ))
    }

    fn serialize_tuple_variant(
        self,
        _enum: &'static str,
        _index: u32,
        name: &'static str,
        length: usize,
    ) -> Result<TupleVariant<'k>, Unrepresentable> {
        Ok(TupleVariant {
            shape: self,
            name,
            fields: Vec::with_capacity(length),
        })
    }

    fn serialize_struct_variant(
        self,
        _enum: &'static str,
        _index: u32,
        name: &'static str,
        length: usize,
    ) -> Result<StructVariant<'k>, Unrepresentable> {
        Ok(StructVariant {
            shape: self,
            name,
            fields: Vec::with_capacity(length),
        })
    }

    fn serialize_bool(self, _: bool) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a boolean"))
    }

    fn serialize_i8(self, _: i8) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a signed integer"))
    }

    fn serialize_i16(self, _: i16) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a signed integer"))
    }

    fn serialize_i32(self, _: i32) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a signed integer"))
    }

    fn serialize_i64(self, _: i64) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a signed integer"))
    }

    fn serialize_f32(self, _: f32) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a float"))
    }

    fn serialize_f64(self, _: f64) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a float"))
    }

    fn serialize_char(self, _: char) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a character"))
    }

    fn serialize_str(self, _: &str) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a string"))
    }

    fn serialize_bytes(self, _: &[u8]) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("bytes"))
    }

    fn serialize_none(self) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("an option"))
    }

    fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("an option"))
    }

    fn serialize_unit(self) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a unit"))
    }

    fn serialize_unit_struct(self, _: &'static str) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a unit struct"))
    }

    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: &T,
    ) -> Result<ErrorValue, Unrepresentable> {
        Err(Unrepresentable::Kind("a newtype struct"))
    }

    fn serialize_seq(self, _: Option<usize>) -> Result<Refused, Unrepresentable> {
        Err(Unrepresentable::Kind("a sequence"))
    }

    fn serialize_tuple(self, _: usize) -> Result<Refused, Unrepresentable> {
        Err(Unrepresentable::Kind("a tuple"))
    }

    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Refused, Unrepresentable> {
        Err(Unrepresentable::Kind("a tuple struct"))
    }

    fn serialize_map(self, _: Option<usize>) -> Result<Refused, Unrepresentable> {
        Err(Unrepresentable::Kind("a map"))
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Refused, Unrepresentable> {
        Err(Unrepresentable::Kind("a struct"))
    }
}

impl SerializeTupleVariant for TupleVariant<'_> {
    type Ok = ErrorValue;
    type Error = Unrepresentable;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Unrepresentable> {
        self.fields.push(value.serialize(self.shape)?);
        Ok(())
    }

    fn end(self) -> Result<ErrorValue, Unrepresentable> {
        Ok(variant(self.name, Fields::Tuple(self.fields)))
    }
}

impl SerializeStructVariant for StructVariant<'_> {
    type Ok = ErrorValue;
    type Error = Unrepresentable;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        name: &'static str,
        value: &T,
    ) -> Result<(), Unrepresentable> {
        let value = value.serialize(self.shape)?;
        let field = if name == ACCOUNT_INDEX {
            NamedField {
                name: "account",
                value: self.shape.key_at(&value)?,
            }
        } else {
            NamedField { name, value }
        };
        self.fields.push(field);
        Ok(())
    }

    fn end(self) -> Result<ErrorValue, Unrepresentable> {
        Ok(variant(self.name, Fields::Struct(self.fields)))
    }
}

impl ser::Error for Unrepresentable {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self::Custom(message.to_string())
    }
}

impl fmt::Display for Unrepresentable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kind(kind) => write!(
                formatter,
                "the runtime's error holds {kind}, which a trace has no form for"
            ),
            Self::AccountIndex(index) => {
                write!(
                    formatter,
                    "the runtime's error names account index {index}, past the transaction's keys"
                )
            }
            Self::Custom(message) => write!(
                formatter,
                "the runtime's error could not be read: {message}"
            ),
        }
    }
}

impl std::error::Error for Unrepresentable {}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_instruction::error::InstructionError;
    use solana_transaction_error::TransactionError;

    fn key(byte: u8) -> Address {
        Address::new_from_array([byte; 32])
    }

    fn unit(name: &'static str) -> ErrorValue {
        variant(name, Fields::Unit)
    }

    /// Verifies RQ-VER-020.
    #[test]
    fn shapes_an_instruction_error_with_a_custom_code() {
        let error = TransactionError::InstructionError(0, InstructionError::Custom(1));
        let custom = variant("Custom", Fields::Newtype(Box::new(ErrorValue::Integer(1))));
        let expected = variant(
            "InstructionError",
            Fields::Tuple(vec![ErrorValue::Integer(0), custom]),
        );
        assert_eq!(error_value(&error, &[]), Ok(expected));
    }

    /// Verifies RQ-VER-020.
    #[test]
    fn shapes_variants_without_fields_and_with_one() {
        let budget =
            TransactionError::InstructionError(0, InstructionError::ComputationalBudgetExceeded);
        let shaped = variant(
            "InstructionError",
            Fields::Tuple(vec![
                ErrorValue::Integer(0),
                unit("ComputationalBudgetExceeded"),
            ]),
        );
        assert_eq!(error_value(&budget, &[]), Ok(shaped));
        assert_eq!(
            error_value(&TransactionError::ProgramAccountNotFound, &[]),
            Ok(unit("ProgramAccountNotFound"))
        );
        let duplicate = variant(
            "DuplicateInstruction",
            Fields::Newtype(Box::new(ErrorValue::Integer(0))),
        );
        assert_eq!(
            error_value(&TransactionError::DuplicateInstruction(0), &[]),
            Ok(duplicate)
        );
    }

    /// Verifies RQ-VER-020.
    #[test]
    fn names_the_key_that_an_account_index_counts_to() {
        let error = TransactionError::InsufficientFundsForRent { account_index: 2 };
        let field = NamedField {
            name: "account",
            value: ErrorValue::Key(key(3)),
        };
        let expected = variant("InsufficientFundsForRent", Fields::Struct(vec![field]));
        assert_eq!(error_value(&error, &[key(1), key(2), key(3)]), Ok(expected));
    }

    /// Verifies RQ-VER-020.
    #[test]
    fn refuses_an_account_index_past_the_keys() {
        let error = TransactionError::ProgramExecutionTemporarilyRestricted { account_index: 5 };
        assert_eq!(
            error_value(&error, &[key(1)]),
            Err(Unrepresentable::AccountIndex(5))
        );
    }
}
