# ADR-0006: Run programs in LiteSVM 0.18.4 behind the Runner port

Status: Accepted; ADR-0020 replaces its runtime, and its Runner port, fee payer, unlimited log and environment record stand

## Context

`verify/` must run a built program on given accounts and instruction data and print what it did as a trace
(`docs/seams/trace.md`, RQ-VER-018 to RQ-VER-021). It shares no code with what it judges and decodes instructions only
with Solana's own VM crate (RQ-VER-022). So it needs a runtime that executes programs as a validator does, in process,
with the same output for the same input. A dependency needs a record of what it does, who maintains it, its licence,
its size, and what we would do without it. No option keeps or loses a proof: `verify/` is tested, not proved.

## Options

### LiteSVM 0.18.4

Runs whole transactions in process with Agave 4.3.2's program runtime and `solana-sbpf` 0.23.0. A run returns the log
entries, the calls to other programs in execution order, the compute units used and the `TransactionError`; accounts
are set and read directly. It ships SPL Token 3.5.0, p-token and Token-2022 11.0.0 as ELF files, with Memo, Associated
Token Account, Address Lookup Table and Stake. Maintained by the LiteSVM project (`github.com/LiteSVM/litesvm`).
Licence Apache-2.0. Size: a 548,220-byte crate, 5,245 lines of Rust in `src/`, 1.5 MiB of bundled ELF files, and a
lock file of 460 packages, dev-dependencies included. Needs Rust 1.97.1 or later. Cost: the adapter, and hiding the
transaction it wraps around one instruction. Risk: it is a simulator, so where it differs from a validator our traces
are wrong (HZ-2). Rules out: seeing the privileges a caller gives each account of a call.

### Mollusk 0.18.1

An "SVM program test harness" from Anza (`github.com/anza-xyz/mollusk`). crates.io lists its licence as non-standard;
we have read neither it nor the source, so what it runs and reports is unknown. Cost: unknown. Risk: the licence.

### Agave's runtime crates, driven by code of our own

No wrapper: we would write account loading, the program cache, the sysvars and the transaction loop ourselves.
LiteSVM's `src/lib.rs`, which does that among other things, has 2,290 lines; their like would become ours to test,
over the same Agave crates. This is what we would do without LiteSVM.

### A local validator

The exact runtime, in another process with its own clock. The trace would have to hide its slots and blockhashes, and
every run would pay for starting a validator. Running the same input 100 times becomes slow.

## Decision

- LiteSVM 0.18.4 is the first adapter behind the `Runner` port, pinned as `=0.18.4` with `verify/Cargo.lock`
  committed. Build output stays outside the repository.
- `verify/` depends directly only on LiteSVM and on crates already in its tree, at the versions it resolves:
  `agave-feature-set`, `serde`, `solana-account`, `solana-address`, `solana-compute-budget`, `solana-instruction`,
  `solana-loader-v3-interface`, `solana-message`, `solana-program-runtime`, `solana-sdk-ids`, `solana-sha256-hasher`,
  `solana-transaction` and `solana-transaction-error`. A trace holds no JSON numbers, so a reader and writer of our own
  replace a JSON crate.
- The environment is `LiteSVM::new()`: its mainnet feature list, sysvars and bundled programs. The runner sets no log
  limit, takes the compute unit limit from the request, does not check signatures, and pays fees from a key fixed in its
  source. It never uses LiteSVM's airdrop key, which `new_inner` makes with `Keypair::new()`, random for each instance.
- Under that feature list `replace_spl_token_with_p_token` is active, so the Token program address runs p-token, not
  SPL Token 3.5.0. Token tests run what LiteSVM's mainnet list selects, and a trace's `elf_sha256` names it.
  That mainnet has activated this switch rests on LiteSVM's feature list alone, unconfirmed elsewhere.
- LiteSVM executes with `solana-sbpf`, Solana's own VM crate, so execution meets the VM-crate rule of RQ-VER-022.
- The bundled ELF files are used from Cargo's cache and never copied into this repository.

## What it makes harder

- Upgrading LiteSVM moves Agave and the feature list together: golden traces may change, in a commit that says why.
- `verify/Cargo.lock` pins 364 packages, which must be kept pinned (HZ-7). Building them took 20 seconds on six cores.
- A call's privileges never reach a trace, and the runner must hide the transaction around the instruction.

## What would change our mind

- LiteSVM disagreeing with a validator on recorded vectors (RQ-VER-023) where upstream will not fix it.
- Mollusk's licence read and found usable, with a report that includes a call's privileges.
- LiteSVM falling behind the Agave version that mainnet runs.
- A decision that token tests run SPL Token 3.5.0: it ships too, behind one feature.

## Sources

- `litesvm` 0.18.4 from crates.io, SHA-256 `b2a6dbf0032ee4d7020b10907a679e1aaa686418a809bd25c8b9e25d580ea9f0`, git
  `a5b96c6d5ddee07e414b4588e5b91ed198e728a6`: `Cargo.toml` (licence, repository, Rust version); `Cargo.lock` (460
  packages, Agave crates 4.3.2, `solana-sbpf` 0.23.0); `src/programs/mod.rs` (bundled programs, the p-token switch);
  `src/features.rs` (`MAINNET_ACTIVE_FEATURES`); `src/lib.rs` (`new_inner`, `with_log_bytes_limit`); `src/types.rs`.
- Agave 4.3.2, `github.com/anza-xyz/agave` at `a203300045b405f86c9c84308b2eae76af69ac3b`.
- The crates.io registry API for `litesvm` and `mollusk-svm`: versions, sizes, licences and repositories.
