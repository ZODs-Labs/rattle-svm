# ADR-0020, details: `verify/` on Agave's latest release

## 1. What forces the decision

| Fact | Source |
|---|---|
| LiteSVM 0.18.4 is LiteSVM's latest release and requires `solana-program-runtime ~4.3.2` | `litesvm` 0.18.4, `Cargo.toml` |
| Agave's latest release is v4.5.1; v5.0.0 is an alpha | crates.io, `solana-program-runtime`; tag `v4.5.1` is commit `71c3b6a03aa6cb829635b3a1b57c5be3a4352250` |
| Each Agave crate compiles to nothing without its feature `agave-unstable-api`, at 4.3.2 as at 4.5.1 | `src/lib.rs`, first line, of `solana-svm`, `solana-program-runtime`, `solana-syscalls`, `agave-feature-set` and the rest |
| Mollusk 0.18.1 is Mollusk's latest release and requires Agave `^4.4.0` and `solana-message` `^5.0.0` | `mollusk-svm` 0.18.1, `Cargo.toml` |
| Agave 4.5.1 requires `solana-message` `^6.0.0`, through `solana-svm-transaction` 8.0.0 | `solana-svm` 4.5.1 and `solana-program-runtime` 4.5.1, `Cargo.toml` |
| LiteSVM's move to Agave `~4.5.0` is open as a draft | `LiteSVM/litesvm`, pull request 486, head `b5378d8fd7c9426ace074bee5972296b493aea27` |

Cargo keeps one semver-compatible version of a crate in a lock file, so `verify/Cargo.lock` can hold LiteSVM 0.18.4 or
Agave 4.5.1, never both.

## 2. The options, costed

| Option | What runs the transaction | Ours to write | What seam S5 needs from us | Lock, packages | Builds on Agave 4.5.1 |
|---|---|---|---|---|---|
| `solana-svm` 4.5.1 and an adapter | Agave's transaction processor | The adapter: 513 lines more than the LiteSVM adapter, measured | Nothing new: logs, calls, units and the `TransactionError` come back from `solana-svm` | 282 | Yes, measured |
| An adapter on the program runtime | Agave's `InvokeContext`, one instruction | The transaction loop as well: LiteSVM's `src/lib.rs` has 2,290 lines | A log collector, the call record, the rent checks and every transaction error, ours | About 280, an estimate | Yes |
| Mollusk 0.18.1 as the adapter | Mollusk's harness, one instruction | Little | Its `InstructionError` mapped to a `TransactionError`; calls only with its feature `inner-instructions` | 345 with that feature, measured by resolving | No, measured |
| `solana-program-test` 4.5.1 | Agave's bank | An async client; slots and blockhashes kept out of the trace | Calls only through a simulation | 705, measured by resolving | Yes |
| Wait for LiteSVM | LiteSVM's own loop | Nothing now | As today | Unknown | Not released |

Lock sizes count packages in a lock that `cargo generate-lockfile` wrote for each option's crates and ours at their
latest releases. Today's `verify/Cargo.lock` holds 365.

New dependencies besides those of section 4, which every option but the last shares in part: the second option adds
none beyond them and drops `solana-svm`; the third adds `mollusk-svm` 0.18.1 (Anza, `github.com/anza-xyz/mollusk`; its
`LICENSE` is the Apache License 2.0, which crates.io lists as non-standard; 108,299 B, 4,949 lines in `src/`) with
`mollusk-svm-result` and `mollusk-svm-error`; the fourth adds `solana-program-test` 4.5.1 (Anza, Apache-2.0, 76,302 B)
and Agave's bank, `solana-runtime`, with some 420 packages more; the fifth adds nothing.

## 3. What Agave's bank does around its transaction processor, and who does it here

`solana-svm` is the loop that Agave's bank calls for every batch (`runtime/src/bank.rs` at v4.5.1, its call of
`load_and_execute_sanitized_transactions`). What the bank does before and after it, the adapter does, each step cited:

| Step | In Agave v4.5.1 | In the adapter |
|---|---|---|
| Sanitize the transaction | `runtime/src/bank.rs`, `RuntimeTransaction::try_create` | `solana-transaction` 6.0.0's `SanitizedTransaction::try_from_legacy_transaction`, signatures not checked |
| Refuse more than 64 accounts locked | `accounts-db/src/account_locks.rs`, `DEFAULT_TX_ACCOUNT_LOCKS` and `validate_account_locks`; `runtime/src/bank.rs`, `get_transaction_account_lock_limits` | The same limit and check |
| Compute budget from compute-budget instructions | `solana-compute-budget-instruction` | The request's limit, as LiteSVM's `with_compute_budget` gave it |
| Fee payer, account loading, program cache, execution, rent checks, logs, calls, return data | `solana-svm` | `solana-svm` itself |
| Store each writable account that a successful transaction touched and passed to a program; on failure, the fee payer | `runtime/src/account_saver.rs`, `collect_accounts_to_store` | The same rule |
| Builtins | `solana-builtins`, `BUILTINS` | Prototype: the system program and the three BPF loaders |
| Sysvars | The bank, from the feature set | Prototype: clock, rent and epoch schedule |
| Feature set | The cluster's feature accounts | Prototype: LiteSVM 0.18.4's mainnet list |
| Log limit | `log_messages_bytes_limit`: `None` gives the default of 10,000 bytes (`solana-svm` 4.5.1, `src/transaction_processor.rs`) | `Some(usize::MAX)`: every entry kept |

## 4. Dependencies that the decision adds

Every one is maintained by Anza (`github.com/anza-xyz/agave`, or `anza-xyz/solana-sdk` for the SDK crates), licensed
Apache-2.0, and, except `solana-svm`, already in today's lock through LiteSVM. LiteSVM leaves. Sizes are the crate's
bytes on crates.io and the lines in its `src/`.

| Crate | Version | Does | Size | Without it |
|---|---|---|---|---|
| `solana-svm` | 4.5.1 | The transaction processor | 149,866 B, 12,404 lines | The loop of the second option |
| `solana-bpf-loader-program` | 4.5.1 | The BPF loaders, as builtins | 55,844 B, 1,405 lines | No way to run an ELF |
| `solana-syscalls` | 4.5.1 | The system-call table and `create_program_runtime_environment` | 76,730 B, 9,930 lines | Our own copy of the table |
| `solana-system-program` | 4.5.1 | The system program, as a builtin | 29,942 B, 3,474 lines | No calls to the system program |
| `solana-svm-callback`, `solana-svm-feature-set` | 4.5.1 | The account-loading interface; the runtime's feature flags | 3,566 B and 2,399 B | Neither is optional |
| `solana-svm-transaction` | 8.0.0 | Which keys a message writes, signs or invokes | 11,782 B, 958 lines | Our own reading of a message |
| `solana-fee-structure` | 4.1.0 | The fee of a transaction | 7,607 B, 177 lines | A fee of our own |
| `solana-hash`, `solana-clock`, `solana-epoch-schedule`, `solana-rent` | 4.7.0, 4.0.0, 3.4.0, 4.5.0 | The blockhash and the sysvars' types | 6,867 B to 11,482 B each | Sysvars written as bytes by hand |

`solana-sbpf` 0.27.0 stays the VM crate (RQ-VER-022). Agave 4.5.1 pins it with `=`, although sBPF's latest is 0.32.0;
that pin is Agave's, and it is the one a 4.5.1 validator runs.

## 5. Seam S5 and the `compute` event

The format does not change. In the prototype:

- `compute` is `solana-svm`'s `executed_units`. On every case measured below it equals LiteSVM's
  `compute_units_consumed`.
- `invoke` lines come from `inner_instructions`, whose stack height is a `u8` in `solana-message` 6.0.0, as the
  format's depth already is.
- `log` lines come from `log_messages`, with no limit (section 3).
- `result` is `TransactionError` from `solana-transaction-error` 4.1.0; its Serde shape is unchanged, and the runner's
  43 tests pass on it.
- An account the runtime does not hold is written as the format says, with rent epoch 0. `solana-account` 5.4.0's
  `Account::default()` has rent epoch `u64::MAX` (`src/account.rs`), so the runner writes the empty account itself.
  The same default sits in `verify/runner/src/request.rs`, which refuses a zero-lamport state that is not the default;
  RQ-VER-042 names lamports, data, owner and the executable flag, so the check compares those.
- The environment record becomes `{"runner":"agave-runner","agave":"4.5.1","feature_list_sha256":"…"}`. With
  LiteSVM's list, the hash equals the one in today's `verify/litesvm-runner/tests/golden/environment.json`.
- S5's Sources move from Agave 4.3.2 and LiteSVM 0.18.4 to Agave v4.5.1 and `solana-svm` 4.5.1.

## 6. The prototype, and what it measured

A copy of `verify/` at this record's parent commit, outside the repository: `litesvm-runner` replaced by an
`agave-runner` crate on `solana-svm` 4.5.1, every crate at its latest release (`solana-account` 5.4.0,
`solana-instruction` 4.0.0, `solana-message` 6.0.0, `solana-transaction` 6.0.0, `solana-transaction-error` 4.1.0,
`solana-address` 2.10.0, `serde` 1.0.230, `sha2` 0.11.3, `serde_json` 1.0.157), and the LiteSVM adapter's tests,
requests and golden traces ported. To make a difference in a trace the runtime's, it copied LiteSVM 0.18.4's
environment where a trace can see it: the feature list, the rent, builtin and program accounts, and the ELF files of
p-token, the Associated Token Account and Memo programs from LiteSVM's crate. Each command ran as
`heavy timeout 600 <command>`, in `verify/`, with `CARGO_TARGET_DIR` outside it.

| Command | Result |
|---|---|
| `cargo test --workspace --locked --no-fail-fast -- --include-ignored --nocapture`, with `RATTLE_SVM_VECTORS` | `runner` 43 of 43; `vectors` 61 unit tests and 16 others, the ignored ones included: `read-vectors` prints the recorded counts for the 1,000 pinned vectors, and `judge-cases` passes on `sha2` 0.11.3 |
| `cargo test -p agave-runner --locked --no-fail-fast -- --include-ignored --nocapture`, with `RATTLE_SVM_VECTORS` and the benchmark's folder | 24 of 24 unit tests; 7 of 7 tests of `simulate`; 14 of 14 runs; the 11 golden traces equal byte for byte, and one request gives the same bytes 100 times |
| The same run's vector test | Agave 4.5.1's own `serialize_parameters`, prepared as Agave's conformance harness prepares it (`solana-svm`, `src/conformance/setup.rs`), lays out all 1,000 vectors at test-vectors `6255a657ab11f9ccdebd12888b14583be3621605` as each expects: buffer XXH64, regions and account addresses, in 0.58 s |
| The same run's benchmark test | Each of the 32 measured cases of a benchmark record of `bench/harness` gives the compute units that LiteSVM 0.18.4 gave on Agave 4.3.2 (table below) |
| Mollusk 0.18.1 on Agave 4.4.2, in a workspace of its own: `cargo run --locked -- <record> <specs> <built> <folder>` | The same 32 cases give the same compute units, through `process_instruction` and through the bencher |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Three runs, none a verdict: see below |

The benchmark record is a run of `bench/harness` at suite `71f3a13827744b18ffb91a1a9e3641a4a3a8c65a`, with the ELFs
its build wrote, each matching the record's `elf_sha256`; the request files are that commit's.

| Tier | Entrant, program | Cases | Compute units, the same on all three |
|---|---|---|---|
| micro | rosetta Rust, log | 1 | 105 |
| micro | rosetta Rust, compare keys | 2 | 14, 5 |
| core | rosetta Rust, transfer lamports | 9 | 493, 493, 403, 494, 494, 493, 1,987, 493, 329 |
| core | rosetta Pinocchio, transfer lamports | 9 | 27, 27, 13, 27, 27, 27, 62, 27, 5 |
| micro | lean-svm Lean and lean-svm Rust, noop | 4 | 2 each |
| core | lean-svm Rust, counter | 8 | 38, 32, 32, 18, 200,000, 19, 5, 30 |

What the runs found, before the results above:

- The first test run failed `keeps_every_log_entry_however_long_the_log`: `log_messages_bytes_limit: None` keeps
  10,000 bytes (section 3). The adapter passes `Some(usize::MAX)`.
- The second showed every golden trace differing in one field only: the rent epoch of each account the runtime does not
  hold, 0 before and `u64::MAX` after (section 5). Writing the format's empty account made all 11 equal. Logs, calls,
  results, final states and compute units never differed.
- Clippy's first run stopped in `solana-nonce-account` 5.0.0, which does not compile once `solana-account`'s
  `bincode` feature is on without `solana-nonce/serde`; the adapter writes accounts with wincode instead. Its second
  stopped on a file the runner's tests read from `docs/`, missing from the copy. Its third stopped on Mollusk 0.18.1,
  which does not compile against Agave 4.5.1 (`mollusk-svm` 0.18.1, `src/lib.rs` line 979: `SanitizedMessage` does
  not implement `SVMMessage`, since the two come from `solana-message` 5.1.0 and 6.0.0); the prototype's own crates
  compiled and drew 260 pedantic lints (digit separators in the generated feature list, one doc backtick, one boolean
  form), fixed and not linted again. Lint runs on the prototype are therefore not evidence; Part 2's are.

Heavy jobs: seven, three of clippy, three of tests and one of Mollusk: 79 seconds of running and 17 of waiting in all.

## 7. The cross-check of ADR-0018

RQ-VER-070 asks Mollusk's bencher and the runner to agree on one runtime. Mollusk 0.18.1 does not build on Agave 4.5.1,
and Mollusk's `main` (`46ba00e2e805925d90a60d3eedaadf631d5b79c4`) locks Agave 4.4.0; its pull request 394 bumps the
Solana crates. So:

- `verify/cross-check` holds Mollusk in a workspace of its own, on Mollusk's latest release and the Agave release that
  release builds on: 4.4.2 today, the reason written beside the pin as STANDARD §10 asks. Its command prints both
  releases beside each number.
- RQ-VER-070 counts only when that Agave release is the runner's. Until a Mollusk release builds on it, no benchmark
  number is published, as ADR-0018 already says.

The agreement measured on Agave 4.4.2 is evidence about three harnesses, not a cross-check on one runtime: Agave 4.4.2
runs `solana-sbpf` 0.24.0, Agave 4.5.1 runs 0.27.0. Agave's own conformance harness (`solana-svm`'s feature
`conformance`, `src/conformance/instr/harness.rs`) runs one instruction on the same release, and could stand in; it
pulls `protosol` 17.0.0 and `prost`, and was not measured.

Its own workspace has a second reason. Mollusk turns on `solana-program-runtime`'s features `dev-context-only-utils`
and `metrics` (`mollusk-svm` 0.18.1, `Cargo.toml`). Cargo unifies features in one build, so in a shared workspace the
runner would be tested on Agave crates built with test-only code that a validator never runs.

## 8. What LiteSVM's adapter becomes

Removed. It cannot share a lock with Agave 4.5.1. Kept in a workspace of its own, it would run Agave 4.3.2: a third
release, so it could not serve ADR-0018's cross-check, and its lock would hold old pins that only it needs, against
STANDARD §10, for a check that no requirement asks for. Its golden traces carry over: the new runner reproduces all 11 once the empty
account is written as S5 says. LiteSVM can return as a further independent check once it releases on the runner's
Agave release.

## 9. Part 2, after acceptance

One idea per commit, each building and passing its tests on its own:

1. The runner writes the empty account of S5 itself, and its request check compares the fields RQ-VER-042 names. On
   today's crates this changes no trace.
2. `serde` and `sha2` at their latest releases; neither depends on Agave.
3. The mainnet feature list as data with its source, and the programs that golden traces call, fetched at pinned
   releases and hashes; where a release publishes no ELF, the program account read from the cluster with the list.
4. Agave 4.5.1 and the SDK crates it requires, `verify/agave-runner` with its tests, and `verify/litesvm-runner`
   removed: one commit, since LiteSVM and Agave 4.5.1 cannot share the lock, and `solana-account` 5 reaches the
   runner's types.
5. The cross-check's workspace, on Mollusk 0.18.1 and Agave 4.4.2, once `bench/harness` has landed.
6. The citations of Agave v4.5.0 moved to v4.5.1, each line read again at the new tag.
7. Seam S5's Sources, `docs/bench.md`'s runtime, `docs/COMMANDS.md` and `verify/README.md`.

## 10. Sources

- Agave `v4.5.1`, `71c3b6a03aa6cb829635b3a1b57c5be3a4352250`, which every Agave 4.5.1 crate's `.cargo_vcs_info.json`
  names: `runtime/src/bank.rs`, `runtime/src/account_saver.rs`, `accounts-db/src/account_locks.rs`; and, from
  crates.io, `solana-svm` 4.5.1 (`src/transaction_processor.rs`, `src/conformance/`), `solana-program-runtime` 4.5.1,
  `solana-syscalls` 4.5.1 (`create_program_runtime_environment`).
- The checksums of `solana-svm` 4.5.1 (`3aa71bb52d819ca5838f409abed059511adeacadd4df3187825ecb1a31b45d90`),
  `solana-program-runtime` 4.5.1 (`7a196c69c6c2e5e66e39324973de5fc3b7aa58a1393d6c82d06866d4a7b72804`),
  `solana-bpf-loader-program` 4.5.1 (`5095eaa26b6dd5aa1a49e94277297058fc95347f40e5f1ef5005732a5dfe3415`) and
  `solana-syscalls` 4.5.1 (`00d538235e12d4cf26018d264d370ee5fbd13497caf186955d7b7aaec977590d`), from the prototype's
  lock.
- `solana-account` 5.4.0, `src/account.rs`; `solana-svm-log-collector` 4.5.1, `src/lib.rs`; `solana-nonce-account`
  5.0.0, `Cargo.toml` and `src/lib.rs`.
- `mollusk-svm` 0.18.1, git `1cb8b603e995c4ef4fb6cda3c8ed2d30e3972740`: `Cargo.toml`, `LICENSE` (the Apache License
  2.0, which crates.io lists as non-standard), `src/lib.rs`; `anza-xyz/mollusk` at
  `46ba00e2e805925d90a60d3eedaadf631d5b79c4`, `Cargo.toml` and `Cargo.lock`.
- `litesvm` 0.18.4, git `a5b96c6d5ddee07e414b4588e5b91ed198e728a6`: `Cargo.toml`, `src/lib.rs` (the account lock
  limit), `src/utils/rent.rs` (based, as its first line says, on Agave's `svm/src/rent_calculator.rs`),
  `src/features.rs`, `src/programs/mod.rs`.
- `solana-banks-interface` 4.5.1, `src/lib.rs`: what `solana-program-test`'s client returns, calls only in a
  simulation's details.
- The crates.io registry API for versions, licences and sizes; `firedancer-io/test-vectors` at
  `6255a657ab11f9ccdebd12888b14583be3621605`, as `verify/vectors/pins` gives it.
