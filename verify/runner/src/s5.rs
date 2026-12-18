//! Writes a trace in the trace format, seam S5 (`docs/seams/trace.md`).

use crate::encoding::{bytes_text, integer_text, key_text};
use crate::json::{self, Member, Value};
use crate::trace::{ComputeUnits, ErrorValue, Event, Fields, Input, KeyedAccount, Outcome, Trace};
use solana_address::Address;
use solana_instruction::AccountMeta;

const FORMAT: u64 = 1;

/// Writes `trace` in the trace format: one JSON object per line, each line ended by a line feed.
#[must_use]
pub fn render(trace: &Trace) -> String {
    let mut lines = vec![input_line(&trace.input)];
    lines.extend(
        trace
            .accounts
            .iter()
            .map(|account| account_line("account", account)),
    );
    lines.extend(trace.events.iter().map(event_line));
    lines.push(result_line(&trace.outcome));
    if let Outcome::Success { finish } = &trace.outcome {
        lines.extend(finish.iter().map(|account| account_line("finish", account)));
    }
    lines.push(compute_line(trace.compute_units));
    lines.iter().map(|line| json::render(line) + "\n").collect()
}

fn input_line(input: &Input) -> Value {
    object([
        ("kind", text("input")),
        ("format", integer(FORMAT)),
        ("program", key(&input.program)),
        ("loader", key(&input.loader)),
        ("elf_sha256", bytes(&input.elf_sha256)),
        ("data", bytes(&input.data)),
        ("compute_unit_limit", integer(input.compute_unit_limit.0)),
        (
            "accounts",
            Value::List(input.accounts.iter().map(meta).collect()),
        ),
    ])
}

fn meta(account_meta: &AccountMeta) -> Value {
    object([
        ("pubkey", key(&account_meta.pubkey)),
        ("is_signer", Value::Boolean(account_meta.is_signer)),
        ("is_writable", Value::Boolean(account_meta.is_writable)),
    ])
}

fn account_line(kind: &str, keyed: &KeyedAccount) -> Value {
    object([
        ("kind", text(kind)),
        ("pubkey", key(&keyed.pubkey)),
        ("lamports", integer(keyed.account.lamports)),
        ("owner", key(&keyed.account.owner)),
        ("executable", Value::Boolean(keyed.account.executable)),
        ("rent_epoch", integer(keyed.account.rent_epoch)),
        ("data", bytes(&keyed.account.data)),
    ])
}

fn event_line(event: &Event) -> Value {
    match event {
        Event::Log(log) => object([
            ("kind", text("log")),
            ("depth", integer(u64::from(log.depth.0))),
            ("program", key(&log.program)),
            ("text", text(&log.text)),
        ]),
        Event::Invoke(invoke) => object([
            ("kind", text("invoke")),
            ("depth", integer(u64::from(invoke.depth.0))),
            ("program", key(&invoke.program)),
            (
                "accounts",
                Value::List(invoke.accounts.iter().map(key).collect()),
            ),
            ("data", bytes(&invoke.data)),
        ]),
    }
}

fn result_line(outcome: &Outcome) -> Value {
    match outcome {
        Outcome::Success { .. } => object([("kind", text("result")), ("status", text("success"))]),
        Outcome::Failure { error } => object([
            ("kind", text("result")),
            ("status", text("failure")),
            ("error", error_value(error)),
        ]),
    }
}

fn error_value(error: &ErrorValue) -> Value {
    match error {
        ErrorValue::Integer(value) => integer(*value),
        ErrorValue::Key(value) => key(value),
        ErrorValue::Variant { name, fields } => variant_value(name, fields),
    }
}

fn variant_value(name: &str, fields: &Fields) -> Value {
    match fields {
        Fields::Unit => text(name),
        Fields::Newtype(field) => object([(name, error_value(field))]),
        Fields::Tuple(fields) => {
            object([(name, Value::List(fields.iter().map(error_value).collect()))])
        }
        Fields::Struct(fields) => {
            let members = fields.iter().map(|field| Member {
                name: field.name.to_owned(),
                value: error_value(&field.value),
            });
            object([(name, Value::Object(members.collect()))])
        }
    }
}

fn compute_line(units: ComputeUnits) -> Value {
    object([("kind", text("compute")), ("units", integer(units.0))])
}

fn object<const N: usize>(members: [(&str, Value); N]) -> Value {
    let members = members.into_iter().map(|(name, value)| Member {
        name: name.to_owned(),
        value,
    });
    Value::Object(members.collect())
}

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

fn integer(value: u64) -> Value {
    Value::Text(integer_text(value))
}

fn bytes(value: &[u8]) -> Value {
    Value::Text(bytes_text(value))
}

fn key(value: &Address) -> Value {
    Value::Text(key_text(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::{Depth, Invoke, Log, NamedField};
    use solana_account::Account;
    use std::str::FromStr;

    const TRACE_FORMAT: &str = include_str!("../../../docs/seams/trace.md");
    const PROGRAM: &str = "A4EhtzPrshoWnJ5cJEWFy6ZfWfbtjbXLecD4Zy5CAPJj";
    const SOURCE: &str = "daZU23L2SuRfZ79kQruapeGpFwEdtKb8a7R5P6ks7xk";
    const DESTINATION: &str = "7RuaTwjHu747iyNakdZG8YbnFHhYj97DQF9Veucp536J";
    const SYSTEM: &str = "11111111111111111111111111111111";
    const EXAMPLE_RENT_EPOCH: u64 = u64::MAX;

    fn address(text: &str) -> Address {
        Address::from_str(text).unwrap()
    }

    fn example_blocks() -> Vec<Vec<&'static str>> {
        let examples = TRACE_FORMAT.split("## Examples").nth(1).unwrap();
        examples
            .split("```\n")
            .skip(1)
            .step_by(2)
            .map(|block| block.lines().collect())
            .collect()
    }

    fn account(pubkey: &str, lamports: u64, owner: &str, data: &[u8]) -> KeyedAccount {
        let executable = owner != SYSTEM;
        let account = Account {
            lamports,
            data: data.to_vec(),
            owner: address(owner),
            executable,
            rent_epoch: EXAMPLE_RENT_EPOCH,
        };
        KeyedAccount {
            pubkey: address(pubkey),
            account,
        }
    }

    fn example_trace(outcome: Outcome, events: Vec<Event>, units: u64) -> Trace {
        let native_loader = "NativeLoader1111111111111111111111111111111";
        let elf_sha256 =
            bytes_of("7781461bccd964b9a2deb64b6ce3a12090d68fe6b52961c3b4d0ed4a18af3daf");
        let input = Input {
            program: address(PROGRAM),
            loader: address("BPFLoaderUpgradeab1e11111111111111111111111"),
            elf_sha256: elf_sha256.try_into().unwrap(),
            data: 10_u64.to_le_bytes().to_vec(),
            compute_unit_limit: ComputeUnits(200_000),
            accounts: vec![
                AccountMeta::new(address(SOURCE), true),
                AccountMeta::new(address(DESTINATION), false),
                AccountMeta::new_readonly(address(SYSTEM), false),
            ],
        };
        let accounts = vec![
            account(SOURCE, 1_000_000, SYSTEM, &[]),
            account(DESTINATION, 890_880, SYSTEM, &[]),
            account(SYSTEM, 1, native_loader, b"system_program"),
        ];
        let outcome = match outcome {
            Outcome::Success { .. } => Outcome::Success {
                finish: vec![
                    account(SOURCE, 999_990, SYSTEM, &[]),
                    account(DESTINATION, 890_890, SYSTEM, &[]),
                    account(SYSTEM, 1, native_loader, b"system_program"),
                ],
            },
            failed @ Outcome::Failure { .. } => failed,
        };
        Trace {
            input,
            accounts,
            events,
            outcome,
            compute_units: ComputeUnits(units),
        }
    }

    fn bytes_of(hex: &str) -> Vec<u8> {
        let digits = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
        (0..hex.len()).step_by(2).map(digits).collect()
    }

    fn log(text: &str) -> Event {
        Event::Log(Log {
            depth: Depth(1),
            program: address(PROGRAM),
            text: text.to_owned(),
        })
    }

    fn variant(name: &'static str, fields: Fields) -> ErrorValue {
        ErrorValue::Variant { name, fields }
    }

    fn failure(error: ErrorValue) -> Outcome {
        Outcome::Failure { error }
    }

    fn lines(trace: &Trace) -> Vec<String> {
        render(trace).lines().map(str::to_owned).collect()
    }

    /// Verifies RQ-VER-018, RQ-VER-019.
    #[test]
    fn writes_the_successful_example_of_the_trace_format() {
        let events = vec![
            log("Program log: moving 10 lamports"),
            Event::Invoke(Invoke {
                depth: Depth(2),
                program: address(SYSTEM),
                accounts: vec![address(SOURCE), address(DESTINATION)],
                data: bytes_of("020000000a00000000000000"),
            }),
        ];
        let trace = example_trace(Outcome::Success { finish: Vec::new() }, events, 2364);
        assert_eq!(lines(&trace), example_blocks()[0]);
    }

    /// Verifies RQ-VER-019, RQ-VER-020.
    #[test]
    fn writes_a_failure_with_no_finish_lines() {
        let custom = variant("Custom", Fields::Newtype(Box::new(ErrorValue::Integer(1))));
        let error = variant(
            "InstructionError",
            Fields::Tuple(vec![ErrorValue::Integer(0), custom]),
        );
        let trace = example_trace(failure(error), vec![], 412);
        let blocks = example_blocks();
        let (successful, failed) = (&blocks[0], &blocks[1]);
        let expected: Vec<&str> = successful[..4]
            .iter()
            .chain(&failed[..2])
            .copied()
            .collect();
        assert_eq!(lines(&trace), expected);
    }

    /// Verifies RQ-VER-020.
    #[test]
    fn writes_each_shape_of_error_as_the_trace_format_shows_it() {
        let unit = |name| variant(name, Fields::Unit);
        let rent = NamedField {
            name: "account",
            value: ErrorValue::Key(address(DESTINATION)),
        };
        let errors = [
            variant(
                "InstructionError",
                Fields::Tuple(vec![
                    ErrorValue::Integer(0),
                    unit("ProgramFailedToComplete"),
                ]),
            ),
            variant("InsufficientFundsForRent", Fields::Struct(vec![rent])),
            unit("ProgramAccountNotFound"),
        ];
        let blocks = example_blocks();
        for (error, expected) in errors.into_iter().zip(&blocks[1][2..5]) {
            let trace = example_trace(failure(error), vec![], 0);
            assert_eq!(&lines(&trace)[4], expected);
        }
    }

    /// Verifies RQ-VER-019, RQ-VER-021.
    #[test]
    fn writes_log_text_with_the_escapes_of_the_trace_format() {
        let events = vec![log("Program log: tab\there, quote \" and é")];
        let trace = example_trace(
            failure(variant("ProgramAccountNotFound", Fields::Unit)),
            events,
            0,
        );
        assert_eq!(&lines(&trace)[4], example_blocks()[1][5]);
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn ends_every_line_with_one_line_feed_and_nothing_else() {
        let trace = example_trace(failure(variant("AccountInUse", Fields::Unit)), vec![], 0);
        let written = render(&trace);
        assert!(written.ends_with("}\n"));
        assert!(!written.contains("\n\n") && !written.contains('\r') && !written.contains(": "));
        assert!(written.lines().all(|line| line.starts_with("{\"kind\":\"")));
        assert_eq!(
            written.lines().next_back(),
            Some("{\"kind\":\"compute\",\"units\":\"0\"}")
        );
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn writes_the_largest_integers_exactly() {
        let mut trace = example_trace(
            failure(variant("AccountInUse", Fields::Unit)),
            vec![],
            u64::MAX,
        );
        trace.accounts[0].account.lamports = u64::MAX;
        let written = lines(&trace);
        assert!(written[1].contains("\"lamports\":\"18446744073709551615\""));
        assert_eq!(
            written.last().unwrap(),
            "{\"kind\":\"compute\",\"units\":\"18446744073709551615\"}"
        );
    }
}
