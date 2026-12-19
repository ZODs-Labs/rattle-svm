# verify

Runs built programs and records what they did, independently of the code that built them. Nothing here imports
code from the rest of the repository.

| Crate | What it is |
|---|---|
| `runner` | The Runner port and the trace format (`docs/seams/trace.md`): what a run is given, what it returns, and how both are written and read |
| `litesvm-runner` | The first adapter of the port: runs programs in LiteSVM, as ADR-0006 decides, and the `simulate` command |
| `vectors` | The port through which `verify/` reads the conformance vectors of the `vm_serialization` harness, decoded by hand as ADR-0007 decides; the `read-vectors`, `write-cases` and `judge-cases` commands. `vectors/fetch` fetches the vectors (`docs/vectors.md`) |
| `bench` | The benchmark of ADR-0018: the specs and their benchmark cases in `bench/specs/`, the gate, and the `bench` command, which runs entrants' programs on the runner and records what it measured (`docs/bench.md`). `bench/fetch` fetches the entrants and `bench/build` builds them |
| `bench/mollusk` | The `cross-check` command: runs one measured entry of each group in Mollusk's bencher, on the same Agave crates as the runner, and compares compute units (`docs/bench.md`) |

`fetch` fetches the repositories a pins file names, each at its commit, and refuses any whose files differ from its
tree hash. `vectors/fetch` and `bench/fetch` call it with their own pins.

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

## The `read-vectors` command

```
cargo run --locked -p vectors --bin read-vectors -- "$RATTLE_SVM_VECTORS/test-vectors/stable/vm_serialization/fixtures"
```

It reads every entry of the folder, in name order. For each entry it refuses, it prints one line that says why.
Then it prints the counts: what it read and refused, which loader owns each program, which serialization features
are on, and how many expected layouts match the layout that Agave's source gives, with and without each of the two
flag rules in `docs/vectors.md`. It exits with status 1 only when it cannot list the folder.
`vectors/tests/golden/stable-vm-serialization.txt` holds its output for the pinned vectors. The test that compares
the two needs `RATTLE_SVM_VECTORS`, so it is marked ignored and runs with `cargo test -p vectors -- --include-ignored`.

`read-vectors --declarations <folder>` prints instead, for each vector that it reads, a line: the name of its case
module, how many declarations seam S7 (`docs/seams/cases.md`) fixes for that module, and the names of its claims,
separated by spaces, all worked out from the case and not from the text of the module.

## The `write-cases` command

```
cargo run --locked -p vectors --bin write-cases -- <folder of serialization vectors> <new folder>
```

It reads the folder as `read-vectors` does, and writes each vector that it reads as a case, in the AnTT text of seam
S7, into the new folder: the project file, `src/Lib.antt` and one module for each case. A case copies its vector's
data, so it refuses a folder that exists already, a path with `.` or `..`, and a folder inside a git repository, which
it judges by a `.git` in the folder above it or any folder further up, and then makes nothing. It prints why each
vector that it refused was refused, then how many vectors it found, how many cases it wrote and how many it refused.
It exits with status 1, having made nothing, when it cannot list the folder of vectors or makes no folder, and removes
the folder when a later write fails. `toolchain/check-vectors` runs it into a folder of its own and removes that.

## The `judge-cases` command

```
cargo run --locked -p vectors --bin judge-cases -- report <declarations> <report> <known refusals>
cargo run --locked -p vectors --bin judge-cases -- recheck <declarations> <report> <known refusals> <cache files> <kernel output>
```

It decides the verdict of `toolchain/check-vectors` from text: `read-vectors --declarations`, AnTT's report of the
cases, `vectors/known-refusals`, the names in the recheck's folder and what the slow kernel printed over it. `report`
judges the report and prints the recheck's plan, a line `module-in-part <module>` for each module that the recheck
leaves out; `recheck` judges the slow kernel's one call over the cache
for that plan: the folder holds each covered case module's file and none in part, the call checked each module file and
left none, counted its items and passed. It prints what the run checked. Either exits with status
1, saying each reason, when the run fails. It reads JSON with `serde_json` and hashes with `sha2` (ADR-0013).
