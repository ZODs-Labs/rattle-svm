# Trace format

Status: Frozen. This document is seam S5. It changes only by an ADR.

A trace records one run of one instruction: what went in, what the program did, and how the run ended. The simulator
in `verify/` writes traces, and so does any other runner of the same program, such as the reference run. Every value
in a trace has exactly one written form, so two runs did the same thing exactly when their traces are equal, byte for
byte.

## What a run is

A run executes one instruction in a runtime environment that the runner fixes: the runtime and its version, its active
features, its sysvars and the programs it ships. The environment is not in the trace. Two traces can be compared only
when their runners fixed the same environment, or when the reader ignores what the difference changes. Beside every
trace it records, outside the trace itself, `verify/` keeps a record of the environment that made it: the runner, the
runner's version and a hash of its feature list. A recorded trace that changes after an upgrade can then be explained.

The runner wraps the instruction in a transaction that holds this instruction alone. The fee payer, the signatures,
the blockhash and the fee belong to the runner and never appear in a trace. The fee payer is never one of the
instruction's accounts. Every account the instruction marks as a signer has signed.

## Lines

A trace is a sequence of lines, in this order:

| Kind | How many | What it records |
|---|---|---|
| `input` | 1 | The program, its code, the instruction data, the compute unit limit and the account list |
| `account` | 1 per distinct account | An account's state before the run |
| `log` | 0 or more | A log entry the program wrote |
| `invoke` | 0 or more | A call to another program |
| `result` | 1 | Success, or the error the runtime gave |
| `finish` | 1 per distinct account, on success only | An account's state after the run |
| `compute` | 1 | The compute units the run used |

`log` and `invoke` lines interleave in the order the runtime recorded them. `account` and `finish` lines follow the
order in which each account first appears in the input's account list, and an account named twice gets one line. The
last line is always `compute`, so a trace that ends with any other line is incomplete.

A failed run has no `finish` lines: the finish event happens only on success, and the final states of a failed run are
its states before. The runner reads every state back from the runtime, before the run and after it, and never echoes
the request. If the runtime holds different states after a failed run, the runner reports that and prints no trace. If
the runtime refuses the program before it runs, for example because its ELF does not load, there is no trace either:
the runner reports the loader's error and exits with a nonzero status.

## Fields

Each line is a JSON object whose members appear in exactly the order given here, with no others. `kind` comes first.

**`input`**: `kind`, `format`, `program`, `loader`, `elf_sha256`, `data`, `compute_unit_limit`, `accounts`.

- `format` is the version of these rules: `"1"`. A reader refuses a format it does not know.
- `program` is the key of the program that the instruction calls, and `loader` the key of the loader that owns it. The
  loader decides how the program's input is serialized, so the same ELF under two loaders is two different inputs. The
  program always has an ELF: a runner refuses an instruction that calls a built-in program.
- `elf_sha256` is the SHA-256 of the ELF that the runtime runs for `program`.
- `data` is the instruction data. `compute_unit_limit` is the most compute units the run may use, as the runner set it.
- `accounts` is the instruction's account list, in order, with repeats as given. Each item has the members `pubkey`,
  `is_signer` and `is_writable`, in that order.

**`account`** and **`finish`**: `kind`, `pubkey`, `lamports`, `owner`, `executable`, `rent_epoch`, `data`.

- One account's state as the runtime holds it. `data` is printed in full, whatever its length.
- An account that the runtime does not hold, because it never existed or its lamports reached zero, is printed as
  `lamports` `"0"`, `owner` the all-zero key `11111111111111111111111111111111`, `executable` `false`, `rent_epoch`
  `"0"` and `data` `""`.

**`log`**: `kind`, `depth`, `program`, `text`.

- `depth` and `program` say which program wrote the entry: depth 1 is the instruction's program, depth 2 a program it
  calls, and so on, as the runtime numbers them in its `invoke [<depth>]` entries.
- `text` is the runtime's log entry, whole, with its prefix. An entry becomes a `log` line when it starts with one of
  the prefixes the runtime writes for a program's own output:

| Prefix | Written for |
|---|---|
| `Program log: ` | `sol_log_`, `sol_log_64_` and `sol_log_pubkey` |
| `Program data: ` | `sol_log_data`, each field in base64 |
| `Program return: ` | the return data a program set, written by the runtime when that program ends |
| `Program consumption: ` | `sol_log_compute_units_` |

Every other entry is the runtime's own and gives no `log` line: `Program <key> invoke [<depth>]`, `Program <key>
consumed <n> of <m> compute units`, `Program <key> success`, `Program <key> failed: <reason>`, `Log truncated`, and the
messages of built-in programs. The runner reads the `invoke`, `success` and `failed` entries to know which program is
running. The `result` line carries the error in exact form. The per-program counts of `consumed` entries are not kept.

The runner sets no limit on the log. Agave's log collector keeps 10,000 bytes by default and drops later entries that
do not fit; that changes what a validator stores, not what the program did, and the runner needs every `invoke` entry.
Text is always valid UTF-8, because `sol_log_` refuses a message that is not.

**`invoke`**: `kind`, `depth`, `program`, `accounts`, `data`.

- `depth` is the callee's depth, 2 or more. `program` is the callee's key.
- `accounts` lists the keys of the callee's account list, in order, with repeats. `data` is its instruction data.
- The line stands where the runtime logged the callee's `invoke` entry. The runner pairs the n-th such entry with the
  n-th call the runtime recorded, in execution order. If the two lists differ in length, program or depth, the runner
  reports it and prints no trace.
- The line records the call's request only. See "Known limits" for the callee's reply and the privileges of a call.

**`result`**: `kind`, `status`, and on failure `error`. `status` is `"success"` or `"failure"`.

`error` is the runtime's `TransactionError`, written in the externally tagged form that Serde's derive gives it:

- a variant without fields is its name, as a string: `"ProgramAccountNotFound"`;
- a variant with fields is an object with one member, named for the variant, whose value is its one unnamed field, an
  array of its unnamed fields, or an object of its named fields in declaration order;
- every integer is written as in the rest of the trace, so `InstructionError(0, Custom(1))` is
  `{"InstructionError":["0",{"Custom":"1"}]}`.

Two choices keep `error` independent of how the runner built its transaction. A field `account_index`, which counts in
the transaction's key list, is written as `account`, holding the key it names. The instruction index inside
`InstructionError` is always `"0"`, because the transaction holds one instruction.

**`compute`**: `kind`, `units`: the compute units the runtime reports the run used. When the VM itself faults, rather
than a system call, Agave charges every remaining unit while its feature `deplete_cu_meter_on_vm_failure` is active, so
`units` then equals `compute_unit_limit`.

## Encodings

| Value | Written as | Example |
|---|---|---|
| Integer, any width up to 64 bits | A JSON string of its decimal digits, with no sign and no leading zero | `"0"`, `"18446744073709551615"` |
| Boolean | `true` or `false` | `true` |
| Key | A JSON string in base58, as `solana_address::Address` prints it, decoding to exactly 32 bytes | `"11111111111111111111111111111111"` |
| Bytes, including SHA-256 digests | A JSON string of lowercase hex, two digits per byte, `""` when empty | `"0a00000000000000"` |
| Text, fixed words and error names | A JSON string | `"success"` |

- **Integers are strings** because JSON readers differ on large numbers. RFC 8259, section 6, notes that readers often
  hold numbers as IEEE 754 doubles, and promises agreement only for integers from -(2^53)+1 to 2^53-1. Beyond that, a
  token amount or a `rent_epoch` of 2^64-1 can change without a word. A trace holds no JSON number at all.
- **Bytes are hex** because hex has one form per byte string, and byte i sits at characters 2i and 2i+1. Base64 has
  several alphabets and padding rules.
- **Keys are base58** because that is the form Solana's own crates print, so a key in a trace can be checked by eye
  against a program's documentation. A 32-byte key has exactly one base58 form.

The JSON is written one way only:

- No whitespace outside strings. Each object is followed by one line feed (U+000A), the last one too. No carriage
  return, no blank line, no byte-order mark. The file is UTF-8, and its name ends in `.jsonl`.
- In a string, `"` is written `\"` and `\` is written `\\`. U+0008, U+0009, U+000A, U+000C and U+000D are written `\b`,
  `\t`, `\n`, `\f` and `\r`. Every other character below U+0020 is written `\u00` and two lowercase hex digits. All
  other characters, `/`, U+007F and everything beyond ASCII included, are written as themselves.

## Never in a trace

- Times, dates and durations, file paths, host and user names.
- Random values, such as a key made afresh for each run.
- The transaction around the instruction, and the environment: runtime, version, features and sysvars.
- The runtime's own log entries, listed under `log`.
- Anything in the order of a hash map. Every list in a trace has the order this document gives.

## Known limits

- Format 1 records a call's request only. What a callee changed shows only in the final `finish` lines, and in its own
  logs and calls at depth 2 or more. A later format adds the reply, by an ADR, once a runner can observe it.
- An `invoke` line has no privileges for the callee's accounts. The runtime reports a call as its program, its account
  indexes and its data, without them.
- An account named more than once with different `is_signer` or `is_writable` flags keeps each place's flags in
  `input`, as given. The program sees the account with its flags merged over its places: a signer if any place makes
  it one, and writable if any place does.

## Comparing traces

Equal bytes mean the same run. Against a runner that models less, both traces are first reduced the same way. Every
line starts with `{"kind":"<kind>"`, so its kind is known from its first bytes.

- A runner that does not count compute units: drop the `compute` lines and the `log` lines whose `text` starts with
  `Program consumption: `.
- A run that models only the program's own events, such as the reference run on MIR: keep the `log` lines at depth 1
  and the `invoke` lines at depth 2, and drop every other `log` and `invoke` line. That model does not run callees;
  their effect is their reply.

## Examples

These show the shape of each line. Their keys, numbers and bytes are made up; the traces recorded in `verify/` are the
evidence. A program moves 10 lamports by calling the system program:

```
{"kind":"input","format":"1","program":"A4EhtzPrshoWnJ5cJEWFy6ZfWfbtjbXLecD4Zy5CAPJj","loader":"BPFLoaderUpgradeab1e11111111111111111111111","elf_sha256":"7781461bccd964b9a2deb64b6ce3a12090d68fe6b52961c3b4d0ed4a18af3daf","data":"0a00000000000000","compute_unit_limit":"200000","accounts":[{"pubkey":"daZU23L2SuRfZ79kQruapeGpFwEdtKb8a7R5P6ks7xk","is_signer":true,"is_writable":true},{"pubkey":"7RuaTwjHu747iyNakdZG8YbnFHhYj97DQF9Veucp536J","is_signer":false,"is_writable":true},{"pubkey":"11111111111111111111111111111111","is_signer":false,"is_writable":false}]}
{"kind":"account","pubkey":"daZU23L2SuRfZ79kQruapeGpFwEdtKb8a7R5P6ks7xk","lamports":"1000000","owner":"11111111111111111111111111111111","executable":false,"rent_epoch":"18446744073709551615","data":""}
{"kind":"account","pubkey":"7RuaTwjHu747iyNakdZG8YbnFHhYj97DQF9Veucp536J","lamports":"890880","owner":"11111111111111111111111111111111","executable":false,"rent_epoch":"18446744073709551615","data":""}
{"kind":"account","pubkey":"11111111111111111111111111111111","lamports":"1","owner":"NativeLoader1111111111111111111111111111111","executable":true,"rent_epoch":"18446744073709551615","data":"73797374656d5f70726f6772616d"}
{"kind":"log","depth":"1","program":"A4EhtzPrshoWnJ5cJEWFy6ZfWfbtjbXLecD4Zy5CAPJj","text":"Program log: moving 10 lamports"}
{"kind":"invoke","depth":"2","program":"11111111111111111111111111111111","accounts":["daZU23L2SuRfZ79kQruapeGpFwEdtKb8a7R5P6ks7xk","7RuaTwjHu747iyNakdZG8YbnFHhYj97DQF9Veucp536J"],"data":"020000000a00000000000000"}
{"kind":"result","status":"success"}
{"kind":"finish","pubkey":"daZU23L2SuRfZ79kQruapeGpFwEdtKb8a7R5P6ks7xk","lamports":"999990","owner":"11111111111111111111111111111111","executable":false,"rent_epoch":"18446744073709551615","data":""}
{"kind":"finish","pubkey":"7RuaTwjHu747iyNakdZG8YbnFHhYj97DQF9Veucp536J","lamports":"890890","owner":"11111111111111111111111111111111","executable":false,"rent_epoch":"18446744073709551615","data":""}
{"kind":"finish","pubkey":"11111111111111111111111111111111","lamports":"1","owner":"NativeLoader1111111111111111111111111111111","executable":true,"rent_epoch":"18446744073709551615","data":"73797374656d5f70726f6772616d"}
{"kind":"compute","units":"2364"}
```

The same run failing with the program's own error 1 ends with the first two lines below, and has no `finish` lines.
Then come other forms of `result`, and a `log` line whose text needs escapes:

```
{"kind":"result","status":"failure","error":{"InstructionError":["0",{"Custom":"1"}]}}
{"kind":"compute","units":"412"}
{"kind":"result","status":"failure","error":{"InstructionError":["0","ProgramFailedToComplete"]}}
{"kind":"result","status":"failure","error":{"InsufficientFundsForRent":{"account":"7RuaTwjHu747iyNakdZG8YbnFHhYj97DQF9Veucp536J"}}}
{"kind":"result","status":"failure","error":"ProgramAccountNotFound"}
{"kind":"log","depth":"1","program":"A4EhtzPrshoWnJ5cJEWFy6ZfWfbtjbXLecD4Zy5CAPJj","text":"Program log: tab\there, quote \" and é"}
```

## Sources

Crates are read at the versions that the first runner's lock file resolves, from crates.io, whose `.cargo_vcs_info.json`
names the git commit of each.

- ADR-0005, the record of the name of the finish event.
- Agave 4.3.2, `github.com/anza-xyz/agave` at `a203300045b405f86c9c84308b2eae76af69ac3b`:
  `program-runtime/src/stable_log.rs` (the forms of `invoke`, `log`, `data`, `return`, `success` and `failed`
  entries); `program-runtime/src/vm.rs` (the `consumed` and `return` entries; every remaining unit charged when the VM
  faults); `program-runtime/src/invoke_context.rs` (the depth in an `invoke` entry is the stack height);
  `program-runtime/src/serialization.rs` (a program owned by the deprecated loader gets its input in another layout);
  `syscalls/src/logging.rs` (the log system calls and the `consumption` entry); `syscalls/src/lib.rs` (the names the
  log system calls are registered under, and `translate_string_and_do`: a log message must be UTF-8);
  `svm-log-collector/src/lib.rs` (`LOG_MESSAGES_BYTES_LIMIT` and how entries past it are dropped).
- `github.com/anza-xyz/solana-sdk`: `transaction-error` 3.4.0 at `342a32244651d1f9a6811ddf735e4c8c1d557c1a`,
  `src/lib.rs` (`TransactionError` and its Serde derive); `instruction-error` 2.5.0 at
  `e658c42f7dfdbe5431fa9bbf58709824c64ea706`, `src/lib.rs` (`InstructionError`); `address` 2.8.0 at
  `cecbc7d6ca2494093b9cdec595b53d57cd0cf5f1`, `src/lib.rs` (`Display` writes base58); `message` 4.6.0 at
  `43d4100035136101cbc832258c0445d0b830cf36`, `src/compiled_keys.rs` (a key's flags merged over its places in a
  message), `src/inner_instruction.rs` and `src/compiled_instruction.rs` (a recorded call holds a stack height, which is
  1 for the transaction's own instructions, a program index, account indexes and data).
- LiteSVM 0.18.4, `github.com/LiteSVM/litesvm` at `a5b96c6d5ddee07e414b4588e5b91ed198e728a6`: `src/types.rs` (what a
  run returns); `src/utils/inner_instructions.rs` (calls are recorded in execution order).
- RFC 8259, *The JavaScript Object Notation (JSON) Data Interchange Format*, sections 6 and 7.
