# ADR-0020: Run programs in Agave's own transaction processor, at its latest release, behind the Runner port

Status: Accepted, by the owner

## Context

`docs/STANDARD.md` §10 pins every crate at its latest stable release. `verify/` runs programs in LiteSVM 0.18.4
(ADR-0006), LiteSVM's latest release, which requires Agave's crates at `~4.3.2`; Agave's latest is v4.5.1. Cargo keeps
one semver-compatible version of a crate in a lock, so nothing on Agave 4.4 or later shares `verify/Cargo.lock` with
LiteSVM. ADR-0018 moves the runner to the release the vectors pin before a benchmark number counts, and asks Mollusk's
bencher to agree with it (RQ-VER-070). Agave's crates build only with their feature `agave-unstable-api`, which LiteSVM
and Mollusk turn on too: Anza promises them no stable interface. The runner keeps seam S5, RQ-VER-018 to RQ-VER-022,
RQ-VER-040, RQ-VER-041, RQ-VER-046, RQ-VER-053 and RQ-VER-054 (HZ-1, HZ-2), and its pins (HZ-7). This amends
ADR-0006: its runtime gives way; its Runner port, fee payer, unlimited log and environment record stand.

## Options

### Agave's transaction processor, `solana-svm` 4.5.1, driven by an adapter of ours

The loop that Agave's bank runs for each transaction: fee payer, account loading, program cache, execution, rent
checks, logs and calls. The adapter does what the bank does around it, each step cited at v4.5.1: an account store,
sysvars, builtins, the 64-account lock limit, the request's compute budget, and what the bank stores. Measured on a
prototype ([details](0020-run-programs-in-agaves-transaction-processor-details.md), section 6): 513 lines more than the
LiteSVM adapter; `solana-svm` is the one crate new to the lock, which falls from 365 packages to 282. Risk: Agave's
unstable interface, and three of the bank's steps done by us: the lock limit, the compute budget and what it stores.

### Our own adapter on the program runtime, BPF loader and sBPF

One instruction at a time, as Mollusk and Agave's conformance harness run. `solana-svm`'s loop becomes ours too, as in
LiteSVM's 2,290-line `src/lib.rs`, whose rent and lock rules copy Agave's. Risk: a second copy of the validator's
transaction rules to keep true (HZ-2).

### Mollusk 0.18.1 as the adapter

Does not compile against Agave 4.5.1 (measured): its `SanitizedMessage` is `solana-message` 5's, and Agave 4.5.1 takes
6's. On Agave 4.4 it runs one instruction, not a transaction: it reports an `InstructionError`, and a rent failure as
`AccountNotRentExempt` where a validator gives `InsufficientFundsForRent`. ADR-0018 would lose its independent check.

### Agave's bank, through `solana-program-test` 4.5.1

The validator's bank in process, lock limit and storing included: 705 packages, an async client, a genesis per run.

### Wait for LiteSVM on Agave 4.5

LiteSVM's pull request 486, open as a draft, moves it to `~4.5.0`. No date, and LiteSVM keeps its own transaction loop.

## Decision

The first option. On the prototype, with LiteSVM's environment copied, all 11 golden traces are equal byte for byte;
Agave 4.5.1's own serializer lays out all 1,000 pinned vectors as each expects; and 32 benchmark cases give the compute
units that LiteSVM on Agave 4.3.2 and Mollusk 0.18.1 on Agave 4.4.2 give.

- `verify/agave-runner` replaces `verify/litesvm-runner` behind the Runner port. LiteSVM's adapter is removed: in a
  workspace of its own it would run a third release, and could not serve ADR-0018's cross-check.
- Every crate in `verify/` moves to its latest release, the Agave crates pinned with `=4.5.1`.
- The environment becomes ours, as data with a source: mainnet's feature list, read from the cluster's feature
  accounts and kept with its slot and hash; the programs that golden traces call, fetched at pinned releases and
  hashes as the vectors are; Agave's builtins; sysvars from the feature list. Logs get no limit.
- Seam S5 keeps its format. The runner writes an absent account in the format's form itself, since `solana-account`
  5's `Account::default()` has rent epoch `u64::MAX`, not 0. The environment record names Agave's release.
- Mollusk's cross-check gets a workspace of its own, `verify/cross-check`, on Mollusk's latest release and the Agave
  that it builds on, today 4.4.2. RQ-VER-070 counts only when that Agave is the runner's, so no benchmark number is
  published until Mollusk releases on Agave 4.5.

## What it makes harder

- Agave's interface is unstable: each upgrade may change what the adapter calls, and the bank's rules are read again.
- The feature list and the programs that tests call become ours to keep current, and the golden traces run only once
  those programs are fetched, as the vector tests run only once the vectors are.

## What would change our mind

- A trace of ours that a validator, a vector or Mollusk on the same release contradicts.
- LiteSVM, or a crate of Anza's, running whole transactions on Agave's latest release with fewer rules of ours.
- Anza withdrawing `solana-svm`, or Mollusk staying on Agave 4.4 past Agave's next release.

## Sources

Agave `v4.5.1`, `71c3b6a03aa6cb829635b3a1b57c5be3a4352250`; from crates.io, `solana-svm` 4.5.1, `mollusk-svm` 0.18.1
and `litesvm` 0.18.4; LiteSVM pull request 486. Files and commits: the details, section 10.
