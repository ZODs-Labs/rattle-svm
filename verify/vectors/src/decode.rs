//! Reads one vector of the `vm_serialization` harness, a `VMSerializationFixture` of protosol
//! v19.0.0's `proto/vm_serialization.proto`, into a [`Case`], or says why it cannot.

use crate::case::{Account, AccountAddresses, Case, Expected, InstructionAccount, Layout, Region};
use crate::refusal::{Place, Refusal};
use crate::wire::{self, Field, Value};
use solana_address::Address;

/// The harness entry point that every serialization vector names in its metadata.
pub const ENTRY_POINT: &str = "sol_compat_vm_serialize_execute_v1";

/// Reads a serialization vector.
///
/// # Errors
/// When the bytes are not a `VMSerializationFixture` of the pinned schema, name another harness, or
/// describe an instruction that cannot be serialized as given; the [`Refusal`] says which.
pub fn read_case(bytes: &[u8]) -> Result<Case, Refusal> {
    let mut entry_point = None;
    let mut input = None;
    let mut output = None;
    for field in fields(bytes, 0)? {
        let place = |name| Place {
            message: "VMSerializationFixture",
            field: name,
            at: field.at,
        };
        match field.number {
            1 => set_once(
                &mut entry_point,
                metadata(&field, place("metadata"))?,
                place("metadata"),
            )?,
            2 => set_once(
                &mut input,
                instr_context(&field, place("input"))?,
                place("input"),
            )?,
            3 => set_once(
                &mut output,
                effects(&field, place("output"))?,
                place("output"),
            )?,
            number => return Err(unknown("VMSerializationFixture", number, &field)),
        }
    }
    let missing = |field| Refusal::Missing {
        message: "VMSerializationFixture",
        field,
    };
    let entry_point = entry_point.ok_or(missing("metadata"))?;
    if entry_point != ENTRY_POINT {
        return Err(Refusal::NotSerialization(entry_point));
    }
    let input = input.ok_or(missing("input"))?;
    let expected = output.ok_or(missing("output"))?;
    case_of(input, expected)
}

struct Input {
    program_id: Address,
    accounts: Vec<Account>,
    instruction_accounts: Vec<RawInstructionAccount>,
    instruction_data: Vec<u8>,
    compute_units: u64,
    feature_prefixes: Vec<u64>,
}

struct RawInstructionAccount {
    index: u32,
    is_signer: bool,
    is_writable: bool,
}

fn case_of(input: Input, expected: Expected) -> Result<Case, Refusal> {
    let accounts = input.accounts.len();
    let mut instruction_accounts = Vec::with_capacity(input.instruction_accounts.len());
    for (instruction_account, raw) in input.instruction_accounts.iter().enumerate() {
        let account = usize::try_from(raw.index)
            .ok()
            .filter(|account| *account < accounts)
            .ok_or(Refusal::NoSuchAccount {
                instruction_account,
                index: raw.index,
                accounts,
            })?;
        instruction_accounts.push(InstructionAccount {
            account,
            is_signer: raw.is_signer,
            is_writable: raw.is_writable,
        });
    }
    if let Expected::Serialized(layout) = &expected
        && layout.account_addresses.len() != instruction_accounts.len()
    {
        return Err(Refusal::AddressCount {
            given: layout.account_addresses.len(),
            instruction_accounts: instruction_accounts.len(),
        });
    }
    Ok(Case {
        program_id: input.program_id,
        accounts: input.accounts,
        instruction_accounts,
        instruction_data: input.instruction_data,
        compute_units: input.compute_units,
        feature_prefixes: input.feature_prefixes,
        expected,
    })
}

fn metadata(field: &Field<'_>, place: Place) -> Result<String, Refusal> {
    let (bytes, start) = payload(field, place)?;
    let mut entry_point = None;
    for inner in fields(bytes, start)? {
        let place = Place {
            message: "FixtureMetadata",
            field: "fn_entrypoint",
            at: inner.at,
        };
        match inner.number {
            1 => {
                let (text, _) = payload(&inner, place)?;
                let text = std::str::from_utf8(text).map_err(|_| Refusal::NotText(place))?;
                set_once(&mut entry_point, text.to_owned(), place)?;
            }
            number => return Err(unknown("FixtureMetadata", number, &inner)),
        }
    }
    Ok(entry_point.unwrap_or_default())
}

fn instr_context(field: &Field<'_>, place: Place) -> Result<Input, Refusal> {
    let (bytes, start) = payload(field, place)?;
    let mut program_id = None;
    let mut instruction_data = None;
    let mut compute_units = None;
    let mut feature_prefixes = None;
    let mut accounts = Vec::new();
    let mut instruction_accounts = Vec::new();
    for inner in fields(bytes, start)? {
        let place = |name| Place {
            message: "InstrContext",
            field: name,
            at: inner.at,
        };
        match inner.number {
            1 => set_once(
                &mut program_id,
                address(&inner, place("program_id"))?,
                place("program_id"),
            )?,
            3 => accounts.push(account(&inner, place("accounts"))?),
            4 => instruction_accounts.push(instruction_account(&inner, place("instr_accounts"))?),
            5 => set_once(
                &mut instruction_data,
                payload(&inner, place("data"))?.0.to_vec(),
                place("data"),
            )?,
            6 => set_once(
                &mut compute_units,
                varint(&inner, place("cu_avail"))?,
                place("cu_avail"),
            )?,
            10 => set_once(
                &mut feature_prefixes,
                feature_set(&inner, place("features"))?,
                place("features"),
            )?,
            number => return Err(unknown("InstrContext", number, &inner)),
        }
    }
    Ok(Input {
        program_id: program_id.ok_or(Refusal::Missing {
            message: "InstrContext",
            field: "program_id",
        })?,
        accounts,
        instruction_accounts,
        instruction_data: instruction_data.unwrap_or_default(),
        compute_units: compute_units.unwrap_or_default(),
        feature_prefixes: feature_prefixes.unwrap_or_default(),
    })
}

fn account(field: &Field<'_>, place: Place) -> Result<Account, Refusal> {
    let (bytes, start) = payload(field, place)?;
    let mut address_of = None;
    let mut lamports = None;
    let mut executable = None;
    let mut owner = None;
    let mut data = None;
    for inner in fields(bytes, start)? {
        let place = |name| Place {
            message: "AcctState",
            field: name,
            at: inner.at,
        };
        match inner.number {
            1 => set_once(
                &mut address_of,
                address(&inner, place("address"))?,
                place("address"),
            )?,
            2 => set_once(
                &mut lamports,
                varint(&inner, place("lamports"))?,
                place("lamports"),
            )?,
            4 => set_once(
                &mut executable,
                boolean(&inner, place("executable"))?,
                place("executable"),
            )?,
            6 => set_once(&mut owner, address(&inner, place("owner"))?, place("owner"))?,
            8 => return Err(Refusal::DataHashInInput(place("data_hash"))),
            9 => set_once(
                &mut data,
                payload(&inner, place("data"))?.0.to_vec(),
                place("data"),
            )?,
            number => return Err(unknown("AcctState", number, &inner)),
        }
    }
    let missing = |field| Refusal::Missing {
        message: "AcctState",
        field,
    };
    Ok(Account {
        address: address_of.ok_or(missing("address"))?,
        lamports: lamports.unwrap_or_default(),
        executable: executable.unwrap_or_default(),
        owner: owner.ok_or(missing("owner"))?,
        data: data.unwrap_or_default(),
    })
}

fn instruction_account(field: &Field<'_>, place: Place) -> Result<RawInstructionAccount, Refusal> {
    let (bytes, start) = payload(field, place)?;
    let mut index = None;
    let mut is_writable = None;
    let mut is_signer = None;
    for inner in fields(bytes, start)? {
        let place = |name| Place {
            message: "InstrAcct",
            field: name,
            at: inner.at,
        };
        match inner.number {
            1 => set_once(&mut index, uint32(&inner, place("index"))?, place("index"))?,
            2 => set_once(
                &mut is_writable,
                boolean(&inner, place("is_writable"))?,
                place("is_writable"),
            )?,
            3 => set_once(
                &mut is_signer,
                boolean(&inner, place("is_signer"))?,
                place("is_signer"),
            )?,
            number => return Err(unknown("InstrAcct", number, &inner)),
        }
    }
    Ok(RawInstructionAccount {
        index: index.unwrap_or_default(),
        is_signer: is_signer.unwrap_or_default(),
        is_writable: is_writable.unwrap_or_default(),
    })
}

fn feature_set(field: &Field<'_>, place: Place) -> Result<Vec<u64>, Refusal> {
    let (bytes, start) = payload(field, place)?;
    let mut prefixes = Vec::new();
    for inner in fields(bytes, start)? {
        let place = Place {
            message: "FeatureSet",
            field: "features",
            at: inner.at,
        };
        match (inner.number, inner.value) {
            (1, Value::Fixed64(prefix)) => prefixes.push(prefix),
            (1, Value::Bytes { bytes: packed, .. }) => {
                let (chunks, rest) = packed.as_chunks::<8>();
                if !rest.is_empty() {
                    return Err(Refusal::PackedLength(place, packed.len()));
                }
                prefixes.extend(chunks.iter().map(|chunk| u64::from_le_bytes(*chunk)));
            }
            (1, _) => return Err(Refusal::WrongWireType(place)),
            (number, _) => return Err(unknown("FeatureSet", number, &inner)),
        }
    }
    Ok(prefixes)
}

fn effects(field: &Field<'_>, place: Place) -> Result<Expected, Refusal> {
    let (bytes, start) = payload(field, place)?;
    let mut has_error = None;
    let mut buffer_xxh64 = None;
    let mut regions = Vec::new();
    let mut account_addresses = Vec::new();
    for inner in fields(bytes, start)? {
        let message = "VMSerializationEffects";
        let place = |name| Place {
            message,
            field: name,
            at: inner.at,
        };
        match inner.number {
            1 => set_once(
                &mut has_error,
                boolean(&inner, place("has_error"))?,
                place("has_error"),
            )?,
            2 => set_once(
                &mut buffer_xxh64,
                fixed64(&inner, place("serialized_memory_hash"))?,
                place("serialized_memory_hash"),
            )?,
            3 => regions.push(region(&inner, place("vm_input_memory_regions"))?),
            4 => account_addresses.push(addresses(&inner, place("serialized_account_metadata"))?),
            number => return Err(unknown(message, number, &inner)),
        }
    }
    if has_error != Some(true) {
        let buffer_xxh64 = buffer_xxh64.unwrap_or_default();
        return Ok(Expected::Serialized(Layout {
            buffer_xxh64,
            regions,
            account_addresses,
        }));
    }
    if buffer_xxh64.is_some() || !regions.is_empty() || !account_addresses.is_empty() {
        return Err(Refusal::FailureWithLayout);
    }
    Ok(Expected::Fails)
}

fn region(field: &Field<'_>, place: Place) -> Result<Region, Refusal> {
    let (bytes, start) = payload(field, place)?;
    let mut vm_address = None;
    let mut size_bytes = None;
    let mut is_writable = None;
    for inner in fields(bytes, start)? {
        let place = |name| Place {
            message: "VMInputMemoryRegion",
            field: name,
            at: inner.at,
        };
        match inner.number {
            1 => set_once(
                &mut vm_address,
                varint(&inner, place("vm_address"))?,
                place("vm_address"),
            )?,
            2 => set_once(
                &mut size_bytes,
                varint(&inner, place("region_size"))?,
                place("region_size"),
            )?,
            3 => set_once(
                &mut is_writable,
                boolean(&inner, place("is_writable"))?,
                place("is_writable"),
            )?,
            number => return Err(unknown("VMInputMemoryRegion", number, &inner)),
        }
    }
    Ok(Region {
        vm_address: vm_address.unwrap_or_default(),
        size_bytes: size_bytes.unwrap_or_default(),
        is_writable: is_writable.unwrap_or_default(),
    })
}

fn addresses(field: &Field<'_>, place: Place) -> Result<AccountAddresses, Refusal> {
    let (bytes, start) = payload(field, place)?;
    let mut values = [None; 5];
    let names = [
        "original_data_len",
        "vm_data_addr",
        "vm_key_addr",
        "vm_lamports_addr",
        "vm_owner_addr",
    ];
    for inner in fields(bytes, start)? {
        let slot = usize::try_from(inner.number)
            .ok()
            .and_then(|number| number.checked_sub(1))
            .filter(|slot| *slot < names.len())
            .ok_or_else(|| unknown("VMSerializedAccountMetadata", inner.number, &inner))?;
        let place = Place {
            message: "VMSerializedAccountMetadata",
            field: names[slot],
            at: inner.at,
        };
        set_once(&mut values[slot], varint(&inner, place)?, place)?;
    }
    let [original_data_bytes, data, key, lamports, owner] = values.map(Option::unwrap_or_default);
    Ok(AccountAddresses {
        original_data_bytes,
        data,
        key,
        lamports,
        owner,
    })
}

fn fields(bytes: &[u8], start: usize) -> Result<Vec<Field<'_>>, Refusal> {
    wire::fields(bytes, start).map_err(Refusal::Wire)
}

fn unknown(message: &'static str, number: u32, field: &Field<'_>) -> Refusal {
    Refusal::UnknownField {
        message,
        number,
        at: field.at,
    }
}

fn set_once<T>(slot: &mut Option<T>, value: T, place: Place) -> Result<(), Refusal> {
    if slot.is_some() {
        return Err(Refusal::Repeated(place));
    }
    *slot = Some(value);
    Ok(())
}

fn payload<'a>(field: &Field<'a>, place: Place) -> Result<(&'a [u8], usize), Refusal> {
    match field.value {
        Value::Bytes { bytes, at } => Ok((bytes, at)),
        _ => Err(Refusal::WrongWireType(place)),
    }
}

fn varint(field: &Field<'_>, place: Place) -> Result<u64, Refusal> {
    match field.value {
        Value::Varint(value) => Ok(value),
        _ => Err(Refusal::WrongWireType(place)),
    }
}

fn fixed64(field: &Field<'_>, place: Place) -> Result<u64, Refusal> {
    match field.value {
        Value::Fixed64(value) => Ok(value),
        _ => Err(Refusal::WrongWireType(place)),
    }
}

fn uint32(field: &Field<'_>, place: Place) -> Result<u32, Refusal> {
    let value = varint(field, place)?;
    u32::try_from(value).map_err(|_| Refusal::TooLarge(place, value))
}

fn boolean(field: &Field<'_>, place: Place) -> Result<bool, Refusal> {
    match varint(field, place)? {
        0 => Ok(false),
        1 => Ok(true),
        value => Err(Refusal::NotABool(place, value)),
    }
}

fn address(field: &Field<'_>, place: Place) -> Result<Address, Refusal> {
    let (bytes, _) = payload(field, place)?;
    let array: [u8; 32] = bytes
        .try_into()
        .map_err(|_| Refusal::NotAnAddress(place, bytes.len()))?;
    Ok(Address::new_from_array(array))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::case::Feature;
    use crate::wire::WireError;

    const LOADER_V2: &str = "BPFLoader2111111111111111111111111111111111";

    fn varint(mut value: u64) -> Vec<u8> {
        let mut bytes = Vec::new();
        while value >= 0x80 {
            bytes.push(u8::try_from(value & 0x7f).unwrap() | 0x80);
            value >>= 7;
        }
        bytes.push(u8::try_from(value).unwrap());
        bytes
    }

    fn tag(number: u32, wire_type: u8) -> Vec<u8> {
        varint((u64::from(number) << 3) | u64::from(wire_type))
    }

    fn number(field: u32, value: u64) -> Vec<u8> {
        [tag(field, 0), varint(value)].concat()
    }

    fn fixed(field: u32, value: u64) -> Vec<u8> {
        [tag(field, 1), value.to_le_bytes().to_vec()].concat()
    }

    fn nested(field: u32, payload: &[u8]) -> Vec<u8> {
        let length = u64::try_from(payload.len()).unwrap();
        [tag(field, 2), varint(length), payload.to_vec()].concat()
    }

    fn key(seed: u8) -> Vec<u8> {
        vec![seed; 32]
    }

    fn loader() -> Vec<u8> {
        LOADER_V2.parse::<Address>().unwrap().to_bytes().to_vec()
    }

    fn program_account() -> Vec<u8> {
        [
            nested(1, &key(9)),
            number(2, 5),
            number(4, 1),
            nested(6, &loader()),
            nested(9, b"elf"),
        ]
        .concat()
    }

    fn input(extra: &[u8]) -> Vec<u8> {
        input_with_features(&fixed(1, Feature::AccountDataDirectMapping.prefix()), extra)
    }

    fn input_with_features(features: &[u8], extra: &[u8]) -> Vec<u8> {
        let instruction_account = [number(1, 0), number(2, 1)].concat();
        [
            nested(1, &key(9)),
            nested(3, &program_account()),
            nested(4, &instruction_account),
            nested(5, b"data"),
            number(6, 200_000),
            nested(10, features),
            extra.to_vec(),
        ]
        .concat()
    }

    fn output() -> Vec<u8> {
        let region = [number(1, 4 << 32), number(2, 96), number(3, 1)].concat();
        let addresses = [
            number(1, 3),
            number(2, 10),
            number(3, 11),
            number(4, 12),
            number(5, 13),
        ]
        .concat();
        [fixed(2, 0xfeed), nested(3, &region), nested(4, &addresses)].concat()
    }

    fn vector(input: &[u8], output: &[u8]) -> Vec<u8> {
        let metadata = nested(1, ENTRY_POINT.as_bytes());
        [nested(1, &metadata), nested(2, input), nested(3, output)].concat()
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn reads_every_field_of_a_serialization_vector() {
        let case = read_case(&vector(&input(&[]), &output())).unwrap();
        assert_eq!(case.program_id(), Address::new_from_array([9; 32]));
        let account = &case.accounts()[0];
        assert_eq!(
            (
                account.lamports,
                account.executable,
                account.data.as_slice()
            ),
            (5, true, &b"elf"[..])
        );
        assert_eq!(account.owner.to_string(), LOADER_V2);
        let instruction_account = case.instruction_accounts()[0];
        assert!(instruction_account.is_writable && !instruction_account.is_signer);
        assert_eq!(
            case.account_of(&instruction_account).address,
            account.address
        );
        assert_eq!(
            (case.instruction_data(), case.compute_units()),
            (&b"data"[..], 200_000)
        );
        assert!(case.enables(Feature::AccountDataDirectMapping));
        assert!(!case.enables(Feature::VirtualAddressSpaceAdjustments));
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn reads_the_expected_layout() {
        let case = read_case(&vector(&input(&[]), &output())).unwrap();
        let Expected::Serialized(layout) = case.expected() else {
            panic!("expected a layout")
        };
        assert_eq!(layout.buffer_xxh64, 0xfeed);
        assert_eq!(
            layout.regions,
            vec![Region {
                vm_address: 4 << 32,
                size_bytes: 96,
                is_writable: true
            }]
        );
        let addresses = AccountAddresses {
            original_data_bytes: 3,
            data: 10,
            key: 11,
            lamports: 12,
            owner: 13,
        };
        assert_eq!(layout.account_addresses, vec![addresses]);
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn reads_features_packed_or_one_by_one() {
        let ids = [
            Feature::VirtualAddressSpaceAdjustments,
            Feature::AccountDataDirectMapping,
        ];
        let packed: Vec<u8> = ids
            .iter()
            .flat_map(|id| id.prefix().to_le_bytes())
            .collect();
        let case = read_case(&vector(
            &input_with_features(&nested(1, &packed), &[]),
            &output(),
        ))
        .unwrap();
        assert!(ids.iter().all(|id| case.enables(*id)));
        let broken = vector(
            &input_with_features(&nested(1, &packed[..9]), &[]),
            &output(),
        );
        assert!(matches!(
            read_case(&broken),
            Err(Refusal::PackedLength(_, 9))
        ));
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn reads_a_vector_that_expects_failure() {
        let case = read_case(&vector(&input(&[]), &number(1, 1))).unwrap();
        assert_eq!(case.expected(), &Expected::Fails);
        let refused = read_case(&vector(&input(&[]), &[number(1, 1), fixed(2, 7)].concat()));
        assert_eq!(refused, Err(Refusal::FailureWithLayout));
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_a_field_that_the_pinned_schema_does_not_define() {
        let refused = read_case(&vector(&input(&number(7, 1)), &output())).unwrap_err();
        assert!(matches!(
            refused,
            Refusal::UnknownField {
                message: "InstrContext",
                number: 7,
                ..
            }
        ));
        assert!(
            refused
                .to_string()
                .contains("InstrContext has field 7 at byte")
        );
        assert!(
            refused
                .to_string()
                .ends_with("the vectors and the pinned schema disagree")
        );
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_a_field_given_twice_or_of_the_wrong_wire_type() {
        let twice = read_case(&vector(&input(&number(6, 1)), &output())).unwrap_err();
        assert!(matches!(
            twice,
            Refusal::Repeated(Place {
                message: "InstrContext",
                field: "cu_avail",
                ..
            })
        ));
        let wrong = read_case(&vector(&input(&fixed(5, 1)), &output())).unwrap_err();
        assert!(matches!(
            wrong,
            Refusal::WrongWireType(Place { field: "data", .. })
        ));
        assert!(wrong.to_string().starts_with("InstrContext.data at byte "));
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_values_outside_their_types() {
        let bad_bool = [nested(1, &key(9)), number(4, 2), nested(6, &loader())].concat();
        let refused = read_case(&vector(&input(&nested(3, &bad_bool)), &output())).unwrap_err();
        assert!(matches!(
            refused,
            Refusal::NotABool(
                Place {
                    field: "executable",
                    ..
                },
                2
            )
        ));
        let big_index = nested(4, &number(1, u64::from(u32::MAX) + 1));
        let refused = read_case(&vector(&input(&big_index), &output())).unwrap_err();
        assert!(matches!(
            refused,
            Refusal::TooLarge(Place { field: "index", .. }, 4_294_967_296)
        ));
        let short_key = read_case(&vector(&[nested(1, &[1; 31])].concat(), &output())).unwrap_err();
        assert!(matches!(
            short_key,
            Refusal::NotAnAddress(
                Place {
                    field: "program_id",
                    ..
                },
                31
            )
        ));
        assert!(
            short_key
                .to_string()
                .ends_with("is 31 bytes long; an address is 32")
        );
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_another_harness_and_a_vector_without_its_parts() {
        let metadata = nested(1, &nested(1, b"sol_compat_instr_execute_v1"));
        let other = [metadata, nested(2, &input(&[])), nested(3, &output())].concat();
        assert_eq!(
            read_case(&other),
            Err(Refusal::NotSerialization(
                "sol_compat_instr_execute_v1".into()
            ))
        );
        assert_eq!(
            read_case(&[]),
            Err(Refusal::Missing {
                message: "VMSerializationFixture",
                field: "metadata"
            })
        );
        let no_output = [
            nested(1, &nested(1, ENTRY_POINT.as_bytes())),
            nested(2, &input(&[])),
        ]
        .concat();
        assert_eq!(
            read_case(&no_output),
            Err(Refusal::Missing {
                message: "VMSerializationFixture",
                field: "output"
            })
        );
        let no_owner = nested(3, &nested(1, &key(4)));
        assert_eq!(
            read_case(&vector(&input(&no_owner), &output())),
            Err(Refusal::Missing {
                message: "AcctState",
                field: "owner"
            })
        );
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_accounts_that_the_case_cannot_have() {
        let hash_only = [nested(1, &key(4)), nested(6, &loader()), fixed(8, 1)].concat();
        let refused = read_case(&vector(&input(&nested(3, &hash_only)), &output())).unwrap_err();
        assert!(matches!(
            refused,
            Refusal::DataHashInInput(Place {
                field: "data_hash",
                ..
            })
        ));
        let stray = nested(4, &number(1, 1));
        let refused = read_case(&vector(&input(&stray), &output())).unwrap_err();
        assert_eq!(
            refused,
            Refusal::NoSuchAccount {
                instruction_account: 1,
                index: 1,
                accounts: 1
            }
        );
        assert_eq!(
            refused.to_string(),
            "instruction account 1 names account 1, but the case gives 1 accounts"
        );
        let two_addresses = [output(), nested(4, &number(1, 1))].concat();
        let refused = read_case(&vector(&input(&[]), &two_addresses)).unwrap_err();
        assert_eq!(
            refused,
            Refusal::AddressCount {
                given: 2,
                instruction_accounts: 1
            }
        );
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn refuses_bytes_that_are_not_protobuf_and_says_where() {
        let refused = read_case(&[0x0a, 0x05, 0x00]).unwrap_err();
        assert_eq!(refused, Refusal::Wire(WireError::Truncated { at: 0 }));
        let wording =
            "not Protobuf: the bytes end before the field or varint at byte 0 is complete";
        assert_eq!(refused.to_string(), wording);
        assert_eq!(refused.kind(), "not Protobuf");
    }
}
