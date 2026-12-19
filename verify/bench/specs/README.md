# The benchmark's specs

Each program of the suite has a written spec, `<program>.md`, and its benchmark cases, in `<program>/`, as ADR-0018
decides. A spec states the program's accounts, its instruction, every check it makes with the error class of each
refusal, and its effects. The benchmark cases are our own data: a success for each instruction, edges of it where the
spec names one, and one benchmark case for each check. They are not the conformance cases of seam S7.

Every program is deployed at the same key, `k7FaK87WHGVXzkaoHb7CdVPgkKDQhZ29VLDeBVbDfYn`, 32 bytes of `0x0b`, so a
benchmark case can name the program as an account's owner. No entrant's own key appears in one.

## A benchmark case

A benchmark case is two files, `<case>.request.jsonl` and `<case>.expected.jsonl`.

The request is a request file, exactly as `verify/README.md` defines it: an `input` line, then an `account` line for
each account whose state the benchmark case sets. Its `data` is the spec's own written form of the instruction. An
entrant's encoder in `verify/bench` turns that form into the entrant's bytes before the run; the gate never compares
instruction bytes.

The expected file says how the run must end:

- **A success** is the lines of the trace format (`docs/seams/trace.md`) that the run must print, of the kinds `log`,
  `invoke`, `result` and `finish`, in their order, byte for byte. That is every log entry, every call, and every byte
  of every account afterwards.
- **A refusal** is one line, `{"kind":"refusal","class":"<class>"}`, naming its error class. Every account keeps its
  state, since the runtime keeps no change of a failed run.

Lines are written as request files are: no whitespace outside strings, members in the order shown, one line feed after
each line.

## Error classes

Entrants number their errors differently, so a refusal is compared by its class, never by its number. A refusal by
the runtime meets a spec's check as well as the program's own does, since on chain the request is refused either way;
the record says which of the two refused, or whether a VM fault emptied the meter, and counts for each entry the
checks its program makes itself.

| Class | Refused because |
|---|---|
| `missing-account` | The instruction names fewer accounts than the program needs |
| `wrong-owner` | An account's owner is not the one the spec requires |
| `missing-signer` | An account that must sign did not |
| `read-only` | An account that must be writable is not |
| `too-small` | An account's data is shorter than the spec requires |
| `overflow` | A result does not fit its integer |
| `insufficient-funds` | An account holds less than the instruction moves |
| `invalid-instruction` | The instruction's data is not the spec's written form |
| `called-program` | A program the entry calls refused |

`verify/bench` gives each class the runtime's errors that stand for it, and each entrant the errors of its own that
stand for one, with the line of the entrant's source that gives them.
