# verify

Runs built programs and records what they did, independently of the code that built them. Nothing here imports
code from the rest of the repository.

| Crate | What it is |
|---|---|
| `runner` | The Runner port and the trace format (`docs/seams/trace.md`): what a run is given, what it returns, and how both are written and read |
| `litesvm-runner` | The first adapter of the port: runs programs in LiteSVM, as ADR-0006 decides, and the `simulate` command |

## The `simulate` command

```
cargo run --locked --release -p litesvm-runner --bin simulate -- <request.jsonl> [<program-key>=<program.so>]...
```

It deploys each `<program.so>` at its key with the upgradeable loader, runs the request, and prints the trace to
standard output. It prints no trace and exits with status 1 when the request is refused, a program does not load, or
the runtime reports a run that a trace cannot describe; the message on standard error says which. The fee payer is
the runner's own key, `JAQ5MVHbCkSYRzXunsrNuM2m1LS859PGveHfoYPAmcvZ`, which no request may name.

`simulate --environment` prints the record of the environment that every run gets: the runner, the version of
LiteSVM, and the SHA-256 of its active feature list, each feature's key then its activation slot in 8 little-endian
bytes, in key order.

## Golden traces

`litesvm-runner/tests/requests/` holds requests to the Token and Associated Token Account programs that LiteSVM
ships, and
`litesvm-runner/tests/golden/` the trace of each, recorded with
`simulate tests/requests/<name>.request.jsonl > tests/golden/<name>.jsonl` from `litesvm-runner/`.
`tests/golden/environment.json` is the output of `simulate --environment` in the same environment, and a test fails
when the environment differs from it, so that a golden trace that changes after an upgrade can be explained. A golden
file changes only in a commit that says why.

## Request files

A request file gives one run its instruction and the states of the accounts it names. It is written in the trace
format's JSON, with the same encodings and the same one written form: no whitespace outside strings, members in the
order below, integers as decimal strings, bytes as lowercase hex and keys in base58, and strings with no escapes,
since no value in a request needs one. Each line ends with a line feed.

The first line is an `input` line, with the members `kind`, `program`, `data`, `compute_unit_limit` and `accounts`.
The account list holds objects with the members `pubkey`, `is_signer` and `is_writable`, as in a trace.

Each further line is an `account` line, exactly as in a trace: `kind`, `pubkey`, `lamports`, `owner`, `executable`,
`rent_epoch` and `data`. It sets the state of an account that the instruction names, before the run. An account the
instruction names without an `account` line keeps whatever the runtime holds for it, such as a program it ships.

A request is refused when an `account` line names an account that the instruction does not, when two lines name one
account, and when a state has 0 lamports but any other field set, since the runtime holds no such account.

```
{"kind":"input","program":"TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA","data":"","compute_unit_limit":"200000","accounts":[]}
```
