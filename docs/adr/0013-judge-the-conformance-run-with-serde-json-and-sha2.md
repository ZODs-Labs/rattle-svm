# ADR-0013: The conformance run is judged in Rust, reading JSON with `serde_json` and hashing with `sha2`

Status: Proposed

## Context

`toolchain/check-vectors` checks our model on every serialization vector (ADR-0010). Its verdict reads AnTT's report
of the cases, which is JSON (Rattle's `antt/docs/tooling.md`, lines 121 and 347 to 356), and records each refused
claim by the SHA-256 of AnTT's message for it. Its first form read the report with the host's `jq`, hashed with the
host's `sha256sum`, and took the claims to recheck from the writer's text with `sed`. Neither host tool is pinned, and
the writer's text is what the run judges, so a verdict resting on them rests on what nobody pinned or checked. The
standard pins every tool and crate and asks an ADR for a new dependency; `verify/` imports nothing of ours (ADR-0003).

## Options

### A Rust judge, with `serde_json` and `sha2`, which the lock already holds

`judge-cases` in `verify/vectors`, beside `read-vectors`, decides steps 4 to 7 from text, and takes each module's
claims from `read-vectors --declarations`, the reader's side. Both crates are in `verify/Cargo.lock` already, by
checksum, through LiteSVM's tree, so adding them changes no version there, only `vectors`' list of dependencies:

| Crate | Version | Checksum in the lock | Licence | Kept by | Size | In the lock through |
|---|---|---|---|---|---|---|
| `serde_json` | 1.0.157 | `debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc` | MIT OR Apache-2.0 | the serde-rs project, `github.com/serde-rs/json` | 160 KiB crate, 18,609 lines in `src/` | `solana-bls-signatures`, `solana-zk-sdk` |
| `sha2` | 0.10.9 | `a7507d819769d01a365ab707794a4084392c824f54a7a6a7862f8c3d0892b283` | MIT OR Apache-2.0 | RustCrypto, `github.com/RustCrypto/hashes` | 29 KiB crate, 2,359 lines in `src/` | `solana-sha256-hasher`, `ed25519-dalek` |

Cost: a judge of about 800 lines and 500 of tests; nothing to fetch that the simulator does not fetch already.
Proof: none; tests, T1. Risk: a fault in either crate, shared with the simulator's tree.

### A JSON reader and SHA-256 written by hand

As ADR-0007 reads Protobuf by hand. Cost: some 400 lines more, a hash among them, each tested against published
values. Risk: a second hash of ours where a kept one exists. Rules out nothing that the first option keeps.

### The host's `jq` and `sha256sum`

What the first form did. Costs nothing here, and rests the verdict on tools whose version each host chooses.

### The runner's JSON

`verify/runner/src/json.rs` reads only seam S5's JSON, with no numbers and no null, so not AnTT's report.

## Decision

The judge, with `serde_json` 1.0.157 and `sha2` 0.10.9, pinned with `=` in `verify/Cargo.toml`'s workspace
dependencies and used by `vectors` alone. `check-vectors` only runs the programs and moves files: it reads no JSON and
hashes nothing itself. `read-vectors --declarations` gives each case module's count and claim names, worked out from
the case apart from the writer.

## What it makes harder

- Two more crates in what the verdict trusts. Their tests are theirs; ours cover the judge.
- An upgrade of LiteSVM that moves either crate off its pin keeps two versions in the lock, or moves the pin, by an ADR.

## What would change our mind

- AnTT giving its report in another form, or the judge needing more of JSON than `serde_json`'s `Value`.
- A fault found in either crate at its pin.

## Sources

- `verify/Cargo.lock` at this commit, its entries for the two crates. Each crate's `Cargo.toml` from crates.io at that
  version, for its licence, repository and `rust-version` (1.71 for `serde_json`), and its `src/` for the lines.
- Rattle at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: `antt/docs/tooling.md`, lines 121 and 347 to 356.
