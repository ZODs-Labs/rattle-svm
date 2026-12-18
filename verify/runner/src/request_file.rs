//! Reads a request file: an `input` line, then an `account` line for each state the request gives,
//! each written exactly as the trace format writes it (`verify/README.md`).

use crate::encoding::{read_bytes, read_integer, read_key};
use crate::request::{Request, RequestError};
use crate::trace::{ComputeUnits, KeyedAccount};
use solana_account::Account;
use solana_address::Address;
use solana_instruction::{AccountMeta, Instruction};
use std::fmt;

/// Why a request file could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// The file is empty.
    Empty,
    /// The last line has no line feed after it.
    Unterminated,
    /// A line is not what its place in the file needs.
    Line {
        /// The line, counted from 1.
        line: usize,
        /// What is wrong with it.
        problem: LineProblem,
    },
    /// The lines are well formed, but the request they make is refused.
    Request(RequestError),
}

/// Where and how one line of a request file leaves the trace format's one written form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineProblem {
    /// The form has this text at this byte, and the line does not.
    Form {
        /// The byte of the line, counted from 0.
        offset: usize,
        /// The rest of the text the form has there.
        expected: &'static str,
    },
    /// The form has `true` or `false` at this byte.
    Boolean {
        /// The byte of the line, counted from 0.
        offset: usize,
    },
    /// The line goes on after its object ends.
    TrailingText {
        /// The byte where the object ends, counted from 0.
        offset: usize,
    },
    /// A member's value is not of the form it needs.
    Member {
        /// The member.
        name: &'static str,
        /// The form it needs.
        expected: Expected,
    },
}

/// The form a member's value needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    /// A string of decimal digits with no leading zero, at most 2^64 - 1.
    Integer,
    /// A string of lowercase hex, two digits per byte.
    Bytes,
    /// A string holding the base58 form of a 32-byte key.
    Key,
}

/// Reads a request file: an `input` line, then one `account` line for each account whose state
/// the request gives. Every line is written as the trace format writes it.
///
/// # Errors
/// [`ReadError`] naming the line that is wrong and how, or why the request it makes is refused.
pub fn read_request(text: &str) -> Result<Request, ReadError> {
    if text.is_empty() {
        return Err(ReadError::Empty);
    }
    let body = text.strip_suffix('\n').ok_or(ReadError::Unterminated)?;
    let mut lines = body.split('\n').zip(1..);
    let (instruction, compute_unit_limit) = match lines.next() {
        Some((first, number)) => read_input(first).map_err(|problem| at(number, problem))?,
        None => return Err(ReadError::Empty),
    };
    let accounts = lines
        .map(|(line, number)| read_account(line).map_err(|problem| at(number, problem)))
        .collect::<Result<Vec<_>, _>>()?;
    Request::new(instruction, compute_unit_limit, accounts).map_err(ReadError::Request)
}

fn read_input(line: &str) -> Result<(Instruction, ComputeUnits), LineProblem> {
    let mut cursor = Cursor { line, offset: 0 };
    cursor.literal(r#"{"kind":"input","program":"#)?;
    let program = key(cursor.text()?, "program")?;
    cursor.literal(r#","data":"#)?;
    let data = bytes(cursor.text()?, "data")?;
    cursor.literal(r#","compute_unit_limit":"#)?;
    let limit = integer(cursor.text()?, "compute_unit_limit")?;
    cursor.literal(r#","accounts":["#)?;
    let accounts = read_metas(&mut cursor)?;
    cursor.literal("}")?;
    cursor.end()?;
    Ok((
        Instruction {
            program_id: program,
            accounts,
            data,
        },
        ComputeUnits(limit),
    ))
}

fn read_metas(cursor: &mut Cursor<'_>) -> Result<Vec<AccountMeta>, LineProblem> {
    let mut metas = Vec::new();
    if cursor.take("]") {
        return Ok(metas);
    }
    while cursor.offset < cursor.line.len() {
        metas.push(read_meta(cursor)?);
        if cursor.take("]") {
            return Ok(metas);
        }
        cursor.literal(",")?;
    }
    Err(cursor.form("]"))
}

fn read_meta(cursor: &mut Cursor<'_>) -> Result<AccountMeta, LineProblem> {
    cursor.literal(r#"{"pubkey":"#)?;
    let pubkey = key(cursor.text()?, "pubkey")?;
    cursor.literal(r#","is_signer":"#)?;
    let is_signer = cursor.boolean()?;
    cursor.literal(r#","is_writable":"#)?;
    let is_writable = cursor.boolean()?;
    cursor.literal("}")?;
    Ok(AccountMeta {
        pubkey,
        is_signer,
        is_writable,
    })
}

fn read_account(line: &str) -> Result<KeyedAccount, LineProblem> {
    let mut cursor = Cursor { line, offset: 0 };
    cursor.literal(r#"{"kind":"account","pubkey":"#)?;
    let pubkey = key(cursor.text()?, "pubkey")?;
    cursor.literal(r#","lamports":"#)?;
    let lamports = integer(cursor.text()?, "lamports")?;
    cursor.literal(r#","owner":"#)?;
    let owner = key(cursor.text()?, "owner")?;
    cursor.literal(r#","executable":"#)?;
    let executable = cursor.boolean()?;
    cursor.literal(r#","rent_epoch":"#)?;
    let rent_epoch = integer(cursor.text()?, "rent_epoch")?;
    cursor.literal(r#","data":"#)?;
    let data = bytes(cursor.text()?, "data")?;
    cursor.literal("}")?;
    cursor.end()?;
    Ok(KeyedAccount {
        pubkey,
        account: Account {
            lamports,
            data,
            owner,
            executable,
            rent_epoch,
        },
    })
}

fn integer(text: &str, name: &'static str) -> Result<u64, LineProblem> {
    read_integer(text).ok_or(LineProblem::Member {
        name,
        expected: Expected::Integer,
    })
}

fn bytes(text: &str, name: &'static str) -> Result<Vec<u8>, LineProblem> {
    read_bytes(text).ok_or(LineProblem::Member {
        name,
        expected: Expected::Bytes,
    })
}

fn key(text: &str, name: &'static str) -> Result<Address, LineProblem> {
    read_key(text).ok_or(LineProblem::Member {
        name,
        expected: Expected::Key,
    })
}

fn at(line: usize, problem: LineProblem) -> ReadError {
    ReadError::Line { line, problem }
}

/// Strings take no escapes here, since no value of a request needs one.
struct Cursor<'a> {
    line: &'a str,
    offset: usize,
}

impl<'a> Cursor<'a> {
    fn literal(&mut self, expected: &'static str) -> Result<(), LineProblem> {
        let pairs = self.rest().bytes().zip(expected.bytes());
        let matching = pairs.take_while(|(found, wanted)| found == wanted).count();
        if matching == expected.len() {
            self.offset += matching;
            return Ok(());
        }
        let missing = expected.get(matching..).unwrap_or(expected);
        Err(LineProblem::Form {
            offset: self.offset + matching,
            expected: missing,
        })
    }

    fn take(&mut self, expected: &str) -> bool {
        let is_next = self.rest().starts_with(expected);
        if is_next {
            self.offset += expected.len();
        }
        is_next
    }

    fn text(&mut self) -> Result<&'a str, LineProblem> {
        self.literal("\"")?;
        let rest = self.rest();
        let stop = rest
            .char_indices()
            .find(|(_, character)| matches!(character, '"' | '\\') || character.is_control());
        match stop {
            Some((end, '"')) => {
                let text = rest.get(..end).ok_or(self.form("\""))?;
                self.offset += end + 1;
                Ok(text)
            }
            Some((end, _)) => Err(LineProblem::Form {
                offset: self.offset + end,
                expected: "\"",
            }),
            None => Err(LineProblem::Form {
                offset: self.line.len(),
                expected: "\"",
            }),
        }
    }

    fn boolean(&mut self) -> Result<bool, LineProblem> {
        if self.take("true") {
            Ok(true)
        } else if self.take("false") {
            Ok(false)
        } else {
            Err(LineProblem::Boolean {
                offset: self.offset,
            })
        }
    }

    fn end(&self) -> Result<(), LineProblem> {
        if self.offset == self.line.len() {
            Ok(())
        } else {
            Err(LineProblem::TrailingText {
                offset: self.offset,
            })
        }
    }

    fn form(&self, expected: &'static str) -> LineProblem {
        LineProblem::Form {
            offset: self.offset,
            expected,
        }
    }

    fn rest(&self) -> &'a str {
        self.line.get(self.offset..).unwrap_or("")
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("the request file is empty: it needs an input line"),
            Self::Unterminated => {
                formatter.write_str("the request file's last line needs a line feed")
            }
            Self::Line { line, problem } => write!(formatter, "line {line}: {problem}"),
            Self::Request(refusal) => write!(formatter, "{refusal}"),
        }
    }
}

impl fmt::Display for LineProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Form { offset, expected } => {
                write!(formatter, "at byte {offset}: expected `{expected}`")
            }
            Self::Boolean { offset } => {
                write!(formatter, "at byte {offset}: expected `true` or `false`")
            }
            Self::TrailingText { offset } => {
                write!(
                    formatter,
                    "at byte {offset}: the line goes on after its object"
                )
            }
            Self::Member { name, expected } => write!(formatter, "{name} must be {expected}"),
        }
    }
}

impl fmt::Display for Expected {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Integer => {
                "a string of decimal digits with no leading zero, at most 18446744073709551615"
            }
            Self::Bytes => "a string of lowercase hex, two digits per byte",
            Self::Key => "a string holding the base58 form of a 32-byte key",
        })
    }
}

impl std::error::Error for ReadError {}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
    const OWNER: &str = "11111111111111111111111111111111";
    const SOURCE: &str = "daZU23L2SuRfZ79kQruapeGpFwEdtKb8a7R5P6ks7xk";

    fn input_line(data: &str, accounts: &str) -> String {
        format!(
            r#"{{"kind":"input","program":"{PROGRAM}","data":"{data}","compute_unit_limit":"200000","accounts":[{accounts}]}}"#
        )
    }

    fn meta(pubkey: &str) -> String {
        format!(r#"{{"pubkey":"{pubkey}","is_signer":true,"is_writable":false}}"#)
    }

    fn account_line(pubkey: &str, lamports: &str, data: &str) -> String {
        format!(
            r#"{{"kind":"account","pubkey":"{pubkey}","lamports":"{lamports}","owner":"{OWNER}","executable":false,"rent_epoch":"18446744073709551615","data":"{data}"}}"#
        )
    }

    fn file(lines: &[String]) -> String {
        lines
            .iter()
            .flat_map(|line| [line.as_str(), "\n"])
            .collect()
    }

    fn problem_at(text: &str) -> (usize, LineProblem) {
        match read_request(text) {
            Err(ReadError::Line { line, problem }) => (line, problem),
            other => panic!("expected a line problem, got {other:?}"),
        }
    }

    fn form(offset: usize, expected: &'static str) -> LineProblem {
        LineProblem::Form { offset, expected }
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn reads_an_instruction_and_the_states_it_gives() {
        let text = file(&[
            input_line("03ff", &meta(SOURCE)),
            account_line(SOURCE, "18446744073709551615", "00ff"),
        ]);
        let request = read_request(&text).unwrap();
        let instruction = request.instruction();
        assert_eq!(instruction.program_id, read_key(PROGRAM).unwrap());
        assert_eq!(instruction.data, vec![0x03, 0xff]);
        assert_eq!(
            instruction.accounts,
            vec![AccountMeta::new_readonly(read_key(SOURCE).unwrap(), true)]
        );
        assert_eq!(request.compute_unit_limit(), ComputeUnits(200_000));
        let state = &request.accounts()[0];
        assert_eq!(
            (state.account.lamports, state.account.data.as_slice()),
            (u64::MAX, [0x00, 0xff].as_slice())
        );
        assert_eq!(
            (state.account.owner, state.account.rent_epoch),
            (read_key(OWNER).unwrap(), u64::MAX)
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn reads_empty_data_and_lists_of_none_and_of_several() {
        let request = read_request(&file(&[input_line("", "")])).unwrap();
        assert_eq!(
            (
                request.instruction().data.len(),
                request.instruction().accounts.len()
            ),
            (0, 0)
        );
        let several = format!("{},{}", meta(SOURCE), meta(OWNER));
        let request = read_request(&file(&[input_line("", &several)])).unwrap();
        assert_eq!(request.instruction().accounts.len(), 2);
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_a_file_that_is_empty_or_unterminated() {
        assert_eq!(read_request(""), Err(ReadError::Empty));
        assert_eq!(
            read_request(&input_line("", "")),
            Err(ReadError::Unterminated)
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn names_the_line_and_the_member_that_is_wrong() {
        let good = input_line("", &meta(SOURCE));
        let cases = [
            (
                file(&[good.clone(), account_line(SOURCE, "01", "")]),
                2,
                Expected::Integer,
                "lamports",
            ),
            (
                file(&[good.clone(), account_line(SOURCE, "1", "0A")]),
                2,
                Expected::Bytes,
                "data",
            ),
            (
                file(&[input_line("", &meta("not-a-key"))]),
                1,
                Expected::Key,
                "pubkey",
            ),
        ];
        for (text, line, expected, name) in cases {
            assert_eq!(
                problem_at(&text),
                (line, LineProblem::Member { name, expected })
            );
        }
    }

    /// Verifies RQ-VER-018, RQ-VER-021.
    #[test]
    fn refuses_lines_not_in_the_one_written_form() {
        let good = input_line("", "");
        let spaced = good.replacen("\"kind\":", "\"kind\": ", 1);
        assert_eq!(
            problem_at(&file(&[spaced])),
            (1, form(8, "\"input\",\"program\":"))
        );
        let escaped = good.replacen("input", "\\u0069nput", 1);
        assert_eq!(
            problem_at(&file(&[escaped])),
            (1, form(9, "input\",\"program\":"))
        );
        let slashed = good.replacen(PROGRAM, &PROGRAM.replacen('T', "\\/T", 1), 1);
        let slash = slashed.find('\\').unwrap();
        assert_eq!(problem_at(&file(&[slashed])), (1, form(slash, "\"")));
        let number = good.replacen("\"200000\"", "200000", 1);
        let digits = number.find("200000").unwrap();
        assert_eq!(problem_at(&file(&[number])), (1, form(digits, "\"")));
        let carriage = format!("{good}\r\n");
        assert_eq!(
            problem_at(&carriage),
            (1, LineProblem::TrailingText { offset: good.len() })
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_members_out_of_order_missing_or_extra() {
        let good = input_line("", "");
        let swapped = r#""compute_unit_limit":"200000","data":"""#;
        let reordered = good.replacen(r#""data":"","compute_unit_limit":"200000""#, swapped, 1);
        let at_data = reordered.find(",\"compute_unit_limit\"").unwrap() + 2;
        assert_eq!(
            problem_at(&file(&[reordered])),
            (1, form(at_data, "data\":"))
        );
        let extra = good.replacen(r#""accounts":[]"#, r#""accounts":[],"note":"x""#, 1);
        let at_note = extra.find(",\"note\"").unwrap();
        assert_eq!(problem_at(&file(&[extra])), (1, form(at_note, "}")));
        let short_meta = good.replacen(
            "[]",
            &format!(r#"[{{"pubkey":"{SOURCE}","is_signer":true}}]"#),
            1,
        );
        let at_end = short_meta.find("true}").unwrap() + 4;
        assert_eq!(
            problem_at(&file(&[short_meta])),
            (1, form(at_end, ",\"is_writable\":"))
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_a_line_of_the_wrong_kind_in_each_place() {
        let input = input_line("", &meta(SOURCE));
        let account = account_line(SOURCE, "1", "");
        assert_eq!(
            problem_at(&file(std::slice::from_ref(&account))),
            (1, form(9, "input\",\"program\":"))
        );
        assert_eq!(
            problem_at(&file(&[input.clone(), input.clone()])),
            (2, form(9, "account\",\"pubkey\":"))
        );
        assert_eq!(
            problem_at(&file(&[input, String::new()])),
            (2, form(0, "{\"kind\":\"account\",\"pubkey\":"))
        );
        assert_eq!(
            problem_at(&file(&["[]".to_owned()])),
            (1, form(0, "{\"kind\":\"input\",\"program\":"))
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn refuses_a_flag_that_is_not_true_or_false() {
        let quoted = input_line("", &meta(SOURCE)).replacen(
            "\"is_signer\":true",
            "\"is_signer\":\"true\"",
            1,
        );
        let offset = quoted.find("\"true\"").unwrap();
        assert_eq!(
            problem_at(&file(&[quoted])),
            (1, LineProblem::Boolean { offset })
        );
    }

    /// Verifies RQ-VER-042.
    #[test]
    fn refuses_a_request_whose_states_the_runtime_could_not_hold() {
        let text = file(&[
            input_line("", &meta(SOURCE)),
            account_line(SOURCE, "0", "00"),
        ]);
        let pubkey = read_key(SOURCE).unwrap();
        assert_eq!(
            read_request(&text),
            Err(ReadError::Request(RequestError::EmptyAccountWithState {
                pubkey
            }))
        );
    }

    /// Verifies RQ-VER-018.
    #[test]
    fn says_which_line_is_wrong_and_what_it_needs() {
        let text = file(&[
            input_line("", &meta(SOURCE)),
            account_line(SOURCE, "01", ""),
        ]);
        let message = read_request(&text).unwrap_err().to_string();
        assert_eq!(
            message,
            "line 2: lamports must be a string of decimal digits with no leading zero, at most 18446744073709551615"
        );
        let spaced = input_line("", "").replacen("\"kind\":", "\"kind\": ", 1);
        let message = read_request(&file(&[spaced])).unwrap_err().to_string();
        assert_eq!(
            message,
            "line 1: at byte 8: expected `\"input\",\"program\":`"
        );
    }
}
