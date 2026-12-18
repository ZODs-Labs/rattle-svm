//! Reads a runtime's log and the calls it recorded as the trace's events (`docs/seams/trace.md`, log and
//! invoke).

use crate::trace::{Depth, Event, Invoke, Log};
use solana_address::Address;
use std::fmt;
use std::str::FromStr;

/// The prefixes the runtime writes before a program's own output (Agave's `stable_log.rs`).
const PROGRAM_OUTPUT: [&str; 4] = [
    "Program log: ",
    "Program data: ",
    "Program return: ",
    "Program consumption: ",
];

/// Why the runtime's log and its recorded calls do not describe one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairingError {
    /// An `invoke` entry's depth is not one more than the depth of the program running.
    DepthOutOfOrder {
        /// The entry.
        entry: String,
    },
    /// The entry that starts the run names another program than the instruction's.
    OtherProgram {
        /// The entry.
        entry: String,
    },
    /// An `invoke` entry has no recorded call left to pair with.
    UnrecordedCall {
        /// The entry.
        entry: String,
    },
    /// An `invoke` entry and the recorded call it pairs with differ in program or depth.
    MismatchedCall {
        /// The entry.
        entry: String,
        /// The program of the recorded call.
        recorded: Address,
    },
    /// A recorded call has no `invoke` entry.
    UnloggedCall {
        /// The program of the recorded call.
        program: Address,
    },
    /// A `success` or `failed` entry names another program than the one running.
    UnbalancedEnd {
        /// The entry.
        entry: String,
    },
    /// A program's output appears while no program runs.
    OutputOutsideProgram {
        /// The entry.
        entry: String,
    },
}

/// The events of a run of `program`: each entry of `log` that is a program's own output, kept
/// with the program that wrote it, and each of `calls`, recorded in execution order, where the
/// `invoke` entry it pairs with stands.
///
/// # Errors
/// [`PairingError`] when the log's calls do not nest, or do not pair one for one, by program and
/// depth, with `calls`.
pub fn read_log(
    log: &[String],
    calls: Vec<Invoke>,
    program: Address,
) -> Result<Vec<Event>, PairingError> {
    let mut pairing = Pairing {
        program,
        stack: Vec::new(),
        calls: calls.into_iter(),
        events: Vec::new(),
    };
    for entry in log {
        pairing.read(entry)?;
    }
    match pairing.calls.next() {
        Some(unlogged) => Err(PairingError::UnloggedCall {
            program: unlogged.program,
        }),
        None => Ok(pairing.events),
    }
}

enum Entry {
    Invoke { program: Address, depth: u8 },
    End { program: Address },
    Output,
    Runtime,
}

fn classify(entry: &str) -> Entry {
    if PROGRAM_OUTPUT
        .iter()
        .any(|prefix| entry.starts_with(prefix))
    {
        return Entry::Output;
    }
    let Some((key, rest)) = entry
        .strip_prefix("Program ")
        .and_then(|tail| tail.split_once(' '))
    else {
        return Entry::Runtime;
    };
    let Ok(program) = Address::from_str(key) else {
        return Entry::Runtime;
    };
    if rest == "success" || rest.starts_with("failed: ") {
        return Entry::End { program };
    }
    let depth = rest
        .strip_prefix("invoke [")
        .and_then(|depth| depth.strip_suffix(']'));
    match depth.and_then(|depth| depth.parse().ok()) {
        Some(depth) => Entry::Invoke { program, depth },
        None => Entry::Runtime,
    }
}

struct Pairing {
    program: Address,
    stack: Vec<Address>,
    calls: std::vec::IntoIter<Invoke>,
    events: Vec<Event>,
}

impl Pairing {
    fn read(&mut self, entry: &str) -> Result<(), PairingError> {
        match classify(entry) {
            Entry::Invoke { program, depth } => self.invoke(entry, program, depth),
            Entry::End { program } => self.end(entry, program),
            Entry::Output => self.output(entry),
            Entry::Runtime => Ok(()),
        }
    }

    fn invoke(&mut self, entry: &str, program: Address, depth: u8) -> Result<(), PairingError> {
        if usize::from(depth) != self.stack.len() + 1 {
            return Err(PairingError::DepthOutOfOrder {
                entry: entry.to_owned(),
            });
        }
        if depth == 1 && program != self.program {
            return Err(PairingError::OtherProgram {
                entry: entry.to_owned(),
            });
        }
        if depth > 1 {
            let call = self
                .calls
                .next()
                .ok_or_else(|| PairingError::UnrecordedCall {
                    entry: entry.to_owned(),
                })?;
            if call.program != program || call.depth != Depth(depth) {
                return Err(PairingError::MismatchedCall {
                    entry: entry.to_owned(),
                    recorded: call.program,
                });
            }
            self.events.push(Event::Invoke(call));
        }
        self.stack.push(program);
        Ok(())
    }

    fn end(&mut self, entry: &str, program: Address) -> Result<(), PairingError> {
        if self.stack.pop() == Some(program) {
            Ok(())
        } else {
            Err(PairingError::UnbalancedEnd {
                entry: entry.to_owned(),
            })
        }
    }

    fn output(&mut self, entry: &str) -> Result<(), PairingError> {
        let outside = || PairingError::OutputOutsideProgram {
            entry: entry.to_owned(),
        };
        let program = *self.stack.last().ok_or_else(outside)?;
        let depth = u8::try_from(self.stack.len()).map_err(|_| outside())?;
        self.events.push(Event::Log(Log {
            depth: Depth(depth),
            program,
            text: entry.to_owned(),
        }));
        Ok(())
    }
}

impl fmt::Display for PairingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DepthOutOfOrder { entry } => write!(
                formatter,
                "the log entry {entry:?} is not one call deeper than the program running"
            ),
            Self::OtherProgram { entry } => write!(
                formatter,
                "the log entry {entry:?} starts another program than the instruction's"
            ),
            Self::UnrecordedCall { entry } => write!(
                formatter,
                "the log entry {entry:?} has no recorded call to pair with"
            ),
            Self::MismatchedCall { entry, recorded } => {
                write!(
                    formatter,
                    "the log entry {entry:?} pairs with a recorded call to {recorded}, at another program or depth"
                )
            }
            Self::UnloggedCall { program } => write!(
                formatter,
                "a recorded call to {program} has no invoke entry in the log"
            ),
            Self::UnbalancedEnd { entry } => write!(
                formatter,
                "the log entry {entry:?} ends another program than the one running"
            ),
            Self::OutputOutsideProgram { entry } => write!(
                formatter,
                "the log entry {entry:?} is program output while no program runs"
            ),
        }
    }
}

impl std::error::Error for PairingError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(byte: u8) -> Address {
        Address::new_from_array([byte; 32])
    }

    fn logs(entries: &[String]) -> Vec<String> {
        entries.to_vec()
    }

    fn invoke_entry(program: Address, depth: u8) -> String {
        format!("Program {program} invoke [{depth}]")
    }

    fn call_to(program: Address, depth: u8) -> Invoke {
        Invoke {
            depth: Depth(depth),
            program,
            accounts: vec![key(7)],
            data: vec![1],
        }
    }

    fn log_of(program: Address, depth: u8, text: &str) -> Event {
        Event::Log(Log {
            depth: Depth(depth),
            program,
            text: text.to_owned(),
        })
    }

    /// Verifies RQ-VER-019, RQ-VER-040.
    #[test]
    fn places_each_call_at_its_invoke_entry_and_each_output_with_its_program() {
        let (top, callee) = (key(1), key(2));
        let entries = logs(&[
            invoke_entry(top, 1),
            "Program log: before".to_owned(),
            invoke_entry(callee, 2),
            "Program data: AQI=".to_owned(),
            format!("Program {callee} consumed 10 of 190 compute units"),
            format!("Program return: {callee} AQ=="),
            format!("Program {callee} success"),
            "Program consumption: 180 units remaining".to_owned(),
            format!("Program {top} success"),
        ]);
        let events = read_log(&entries, vec![call_to(callee, 2)], top).unwrap();
        let expected = vec![
            log_of(top, 1, "Program log: before"),
            Event::Invoke(call_to(callee, 2)),
            log_of(callee, 2, "Program data: AQI="),
            log_of(callee, 2, &format!("Program return: {callee} AQ==")),
            log_of(top, 1, "Program consumption: 180 units remaining"),
        ];
        assert_eq!(events, expected);
    }

    /// Verifies RQ-VER-019.
    #[test]
    fn keeps_no_runtime_entries_and_no_events_for_a_silent_program() {
        let top = key(1);
        let entries = logs(&[
            invoke_entry(top, 1),
            format!("Program {top} consumed 100 of 200000 compute units"),
            format!("Program {top} failed: custom program error: 0x1"),
        ]);
        assert_eq!(read_log(&entries, Vec::new(), top), Ok(Vec::new()));
        assert_eq!(read_log(&[], Vec::new(), top), Ok(Vec::new()));
    }

    /// Verifies RQ-VER-040.
    #[test]
    fn refuses_an_invoke_entry_without_a_recorded_call() {
        let (top, callee) = (key(1), key(2));
        let entries = logs(&[invoke_entry(top, 1), invoke_entry(callee, 2)]);
        let refused = read_log(&entries, Vec::new(), top);
        assert_eq!(
            refused,
            Err(PairingError::UnrecordedCall {
                entry: invoke_entry(callee, 2)
            })
        );
    }

    /// Verifies RQ-VER-040.
    #[test]
    fn refuses_a_recorded_call_without_an_invoke_entry() {
        let (top, callee) = (key(1), key(2));
        let refused = read_log(
            &logs(&[invoke_entry(top, 1)]),
            vec![call_to(callee, 2)],
            top,
        );
        assert_eq!(refused, Err(PairingError::UnloggedCall { program: callee }));
    }

    /// Verifies RQ-VER-040.
    #[test]
    fn refuses_a_call_recorded_for_another_program_or_depth() {
        let (top, callee, other) = (key(1), key(2), key(3));
        let entries = logs(&[invoke_entry(top, 1), invoke_entry(callee, 2)]);
        for recorded in [call_to(other, 2), call_to(callee, 3)] {
            let program = recorded.program;
            let refused = read_log(&entries, vec![recorded], top);
            assert_eq!(
                refused,
                Err(PairingError::MismatchedCall {
                    entry: invoke_entry(callee, 2),
                    recorded: program
                })
            );
        }
    }

    /// Verifies RQ-VER-040.
    #[test]
    fn refuses_a_log_whose_calls_do_not_nest() {
        let (top, callee) = (key(1), key(2));
        let skipped = logs(&[invoke_entry(top, 1), invoke_entry(callee, 3)]);
        assert_eq!(
            read_log(&skipped, Vec::new(), top),
            Err(PairingError::DepthOutOfOrder {
                entry: invoke_entry(callee, 3)
            })
        );
        let other_top = logs(&[invoke_entry(callee, 1)]);
        assert_eq!(
            read_log(&other_top, Vec::new(), top),
            Err(PairingError::OtherProgram {
                entry: invoke_entry(callee, 1)
            })
        );
        let wrong_end = logs(&[invoke_entry(top, 1), format!("Program {callee} success")]);
        assert_eq!(
            read_log(&wrong_end, Vec::new(), top),
            Err(PairingError::UnbalancedEnd {
                entry: format!("Program {callee} success")
            })
        );
        let early = logs(&["Program log: early".to_owned()]);
        assert_eq!(
            read_log(&early, Vec::new(), top),
            Err(PairingError::OutputOutsideProgram {
                entry: "Program log: early".to_owned()
            })
        );
    }

    /// Verifies RQ-VER-019.
    #[test]
    fn reads_output_that_imitates_the_runtime_as_output() {
        let top = key(1);
        let imitation = format!("Program log: Program {top} success");
        let entries = logs(&[
            invoke_entry(top, 1),
            imitation.clone(),
            format!("Program {top} success"),
        ]);
        assert_eq!(
            read_log(&entries, Vec::new(), top),
            Ok(vec![log_of(top, 1, &imitation)])
        );
    }
}
