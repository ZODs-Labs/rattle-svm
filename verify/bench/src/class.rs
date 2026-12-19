//! Error classes: what a refusal means, whatever number an entrant gives it
//! (`verify/bench/specs/README.md`), and the runtime's errors that stand for each.

use runner::{ErrorValue, Fields};

/// What a refusal means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass {
    /// The instruction names fewer accounts than the program needs.
    MissingAccount,
    /// An account's owner is not the one the spec requires.
    WrongOwner,
    /// An account that must sign did not.
    MissingSigner,
    /// An account that must be writable is not.
    ReadOnly,
    /// An account's data is shorter than the spec requires.
    TooSmall,
    /// A result does not fit its integer.
    Overflow,
    /// An account holds less than the instruction moves.
    InsufficientFunds,
    /// The instruction's data is not the spec's written form.
    InvalidInstruction,
    /// A program the entry calls refused.
    CalledProgram,
}

/// The error an instruction ended with, as the runtime's `InstructionError` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstructionError {
    /// A variant without fields, by its name.
    Named(&'static str),
    /// `Custom`, the program's own number.
    Custom(u64),
}

/// Variants of `InstructionError` that mean one class in any program, from what each variant's
/// documentation in `solana-instruction-error` says it reports.
const RUNTIME_CLASSES: [(&str, ErrorClass); 12] = [
    ("NotEnoughAccountKeys", ErrorClass::MissingAccount),
    ("IllegalOwner", ErrorClass::WrongOwner),
    ("IncorrectProgramId", ErrorClass::WrongOwner),
    ("ExternalAccountLamportSpend", ErrorClass::WrongOwner),
    ("ExternalAccountDataModified", ErrorClass::WrongOwner),
    ("MissingRequiredSignature", ErrorClass::MissingSigner),
    ("ReadonlyLamportChange", ErrorClass::ReadOnly),
    ("ReadonlyDataModified", ErrorClass::ReadOnly),
    ("AccountDataTooSmall", ErrorClass::TooSmall),
    ("ArithmeticOverflow", ErrorClass::Overflow),
    ("InsufficientFunds", ErrorClass::InsufficientFunds),
    ("InvalidInstructionData", ErrorClass::InvalidInstruction),
];

/// The variants a program's exit code converts into (`solana-instruction-error` 2.5.0, `From<T> for
/// InstructionError`), and `ProgramFailedToComplete`, which a panic or an abort gives.
const PROGRAM_ERRORS: [&str; 27] = [
    "InvalidArgument",
    "InvalidInstructionData",
    "InvalidAccountData",
    "AccountDataTooSmall",
    "InsufficientFunds",
    "IncorrectProgramId",
    "MissingRequiredSignature",
    "AccountAlreadyInitialized",
    "UninitializedAccount",
    "NotEnoughAccountKeys",
    "AccountBorrowFailed",
    "MaxSeedLengthExceeded",
    "InvalidSeeds",
    "BorshIoError",
    "AccountNotRentExempt",
    "UnsupportedSysvar",
    "IllegalOwner",
    "MaxAccountsDataAllocationsExceeded",
    "InvalidRealloc",
    "MaxInstructionTraceLengthExceeded",
    "BuiltinProgramsMustConsumeComputeUnits",
    "InvalidAccountOwner",
    "ArithmeticOverflow",
    "Immutable",
    "IncorrectAuthority",
    "InvalidError",
    "ProgramFailedToComplete",
];

impl ErrorClass {
    const ALL: [Self; 9] = [
        Self::MissingAccount,
        Self::WrongOwner,
        Self::MissingSigner,
        Self::ReadOnly,
        Self::TooSmall,
        Self::Overflow,
        Self::InsufficientFunds,
        Self::InvalidInstruction,
        Self::CalledProgram,
    ];

    /// The class's name, as a case writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::MissingAccount => "missing-account",
            Self::WrongOwner => "wrong-owner",
            Self::MissingSigner => "missing-signer",
            Self::ReadOnly => "read-only",
            Self::TooSmall => "too-small",
            Self::Overflow => "overflow",
            Self::InsufficientFunds => "insufficient-funds",
            Self::InvalidInstruction => "invalid-instruction",
            Self::CalledProgram => "called-program",
        }
    }

    /// The class a case names, if `name` is one.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|class| class.name() == name)
    }
}

impl InstructionError {
    /// The instruction's error in a runtime error, or `None` when the runtime refused the
    /// transaction itself, before or around the instruction.
    #[must_use]
    pub fn of(error: &ErrorValue) -> Option<Self> {
        let ErrorValue::Variant {
            name: "InstructionError",
            fields: Fields::Tuple(fields),
        } = error
        else {
            return None;
        };
        let [ErrorValue::Integer(_), ErrorValue::Variant { name, fields }] = fields.as_slice()
        else {
            return None;
        };
        let name = *name;
        match fields {
            Fields::Unit => Some(Self::Named(name)),
            Fields::Newtype(number) if name == "Custom" => Self::custom(number),
            Fields::Newtype(_) | Fields::Tuple(_) | Fields::Struct(_) => None,
        }
    }

    fn custom(number: &ErrorValue) -> Option<Self> {
        match number {
            ErrorValue::Integer(number) => Some(Self::Custom(*number)),
            ErrorValue::Key(_) | ErrorValue::Variant { .. } => None,
        }
    }

    /// The class this error means in any program, if it means one.
    #[must_use]
    pub fn runtime_class(self) -> Option<ErrorClass> {
        let Self::Named(name) = self else {
            return None;
        };
        RUNTIME_CLASSES
            .iter()
            .find(|(variant, _)| *variant == name)
            .map(|(_, class)| *class)
    }

    /// Whether the program gave this error itself, by its exit code, a panic or an abort, rather
    /// than the runtime by a check of what the program did.
    #[must_use]
    pub fn is_the_programs(self) -> bool {
        match self {
            Self::Custom(_) => true,
            Self::Named(name) => PROGRAM_ERRORS.contains(&name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instruction_error(inner: ErrorValue) -> ErrorValue {
        ErrorValue::Variant {
            name: "InstructionError",
            fields: Fields::Tuple(vec![ErrorValue::Integer(0), inner]),
        }
    }

    fn unit(name: &'static str) -> ErrorValue {
        ErrorValue::Variant {
            name,
            fields: Fields::Unit,
        }
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn reads_every_class_back_from_its_name() {
        for class in ErrorClass::ALL {
            assert_eq!(ErrorClass::from_name(class.name()), Some(class));
        }
        assert_eq!(ErrorClass::from_name("Read-Only"), None);
        assert_eq!(ErrorClass::from_name(""), None);
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn reads_a_named_and_a_custom_instruction_error() {
        let named = instruction_error(unit("ReadonlyLamportChange"));
        assert_eq!(
            InstructionError::of(&named),
            Some(InstructionError::Named("ReadonlyLamportChange"))
        );
        let custom = instruction_error(ErrorValue::Variant {
            name: "Custom",
            fields: Fields::Newtype(Box::new(ErrorValue::Integer(1))),
        });
        assert_eq!(
            InstructionError::of(&custom),
            Some(InstructionError::Custom(1))
        );
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn reads_no_instruction_error_from_a_refused_transaction() {
        assert_eq!(InstructionError::of(&unit("ProgramAccountNotFound")), None);
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn tells_a_programs_own_error_from_a_runtime_check() {
        for own in [
            "NotEnoughAccountKeys",
            "ArithmeticOverflow",
            "ProgramFailedToComplete",
        ] {
            assert!(InstructionError::Named(own).is_the_programs(), "{own}");
        }
        assert!(InstructionError::Custom(1).is_the_programs());
        for runtime in [
            "ExternalAccountLamportSpend",
            "ReadonlyLamportChange",
            "UnbalancedInstruction",
            "ComputationalBudgetExceeded",
        ] {
            assert!(
                !InstructionError::Named(runtime).is_the_programs(),
                "{runtime}"
            );
        }
    }

    /// Verifies RQ-VER-068.
    #[test]
    fn gives_no_class_to_an_error_that_means_one_only_in_some_programs() {
        for name in [
            "InvalidAccountData",
            "ProgramFailedToComplete",
            "UnbalancedInstruction",
        ] {
            assert_eq!(InstructionError::Named(name).runtime_class(), None);
        }
        assert_eq!(InstructionError::Custom(1).runtime_class(), None);
        assert_eq!(
            InstructionError::Named("ExternalAccountLamportSpend").runtime_class(),
            Some(ErrorClass::WrongOwner)
        );
    }
}
