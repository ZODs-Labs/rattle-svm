# ADR-0010: AnTT checks the model on every vector, in cases written afresh for each run and never kept

Status: Proposed

## Context

RQ-VER-023, RQ-PLAT-005 and RQ-PLAT-013 ask that our model allow what validators did in the conformance vectors, and
RQ-PLAT-016 that each row refuse replies no validator gives (HZ-2). Each decision of the model is a `Bool`, so
evaluation decides it: the loader's `may_give`, beside its `statics` (`rattle/logic/guarantees/src/Verified.antt`,
lines 25 to 28), and a row's `accepts` and `allows` (`rattle/logic/semantics/denotation/src/Platform.antt`, 55 to 69).
A serialization vector records the regions, the fields' addresses and the XXH64 of a buffer without account data,
which all 1,000 map directly. We never commit or publish the vectors (`docs/vectors.md`); `verify/` imports nothing of
ours (ADR-0003). A case here is one vector written as AnTT data, with claims about the model on it.

## Options

### Cases generated from the vectors, decided by `refl`

For each vector, an AnTT module: the vector as data, and claims such as `may_give input ≡ true`, each `refl`.
Measured with a toy loader ([details](0010-check-the-model-on-each-vector-in-antt-details.md)): 1,000 cases in 11.5 s
and 2.6 GiB, in one run; one in 0.44 s, nearly all of it the libraries; ten in 0.59 s. Twins were refused with both
sides printed. Cost: a writer of about 500 lines of Rust with tests, a harness of about 300 lines of AnTT, a command,
a seam. Proof: each case a kernel-checked claim, T1. Risk: a writer or comparator at fault; counts and twins catch it.
Rules out keeping the cases, which copy the vectors' data.

### A host program that evaluates through `antt nf`

As Rattle's bootstrap computes (`rattle/bootstrap/modules.sh`, `evaluate`), a process per vector prints the model's
answer. Cost: a runner of many processes in one container, which `run-antt` is not, and the libraries' 0.44 s once a
vector. Proof: none, as `antt nf` refuses no axiom (`antt/docs/tooling.md`, line 315). Rules out a recheck by the slow
kernel, and gains nothing that `antt report` lacks: it names each refused claim with both sides.

### A twin of the model in Rust

Test a Rust copy at scale, and the model against it on samples, as Rattle tests its model of Linux through a twin in
Lean (`rattle/docs/THREAT_MODEL_DETAILS.md`, line 382). Cost: a second model kept in step by hand. Proof: none of the
model. Risk: HZ-2 wherever the two differ, unseen. Rules out a claim about the model itself.

### Do nothing

Costs nothing and rules out a test of the model: `read-vectors` tests our reading of Agave's source, not the model.

## Decision

Generated cases, decided by `refl`: the model itself, judged by the kernel, in a short run. The details give each part.

- `verify/vectors` gains `write-cases`, text only, into a new folder outside every repository. For each vector that
  the reader reads it writes the validator's claims: allowed, or refused where the vector expects a failure; the hash,
  the regions and the addresses; and each data region holding that account's own bytes. Then twins, each to be
  refused: inputs a validator refuses, and a hash, a region, an address and a data byte each off by one. A seventh
  seam, the case format, links it to `theory/conformance/`, which maps a case to the model's input and holds the
  comparators, XXH64 and the kept negative examples.
- `toolchain/check-vectors` refuses uncommitted changes under `theory/` and `spec/`, since `run-antt` mounts the
  working tree at `/repo` for this command alone, and nothing verifies it there as `check-rattle` verifies `/rattle`.
  It checks the cases into a cache of their own, rechecks that cache with the slow kernel (RQ-VER-017), and fails
  unless the report's modules, admitted declarations and files that are no modules match the reader's counts, and the
  refused (vector, claim) pairs equal those of `verify/vectors/known-refusals`, each with its NC and a digest of AnTT's
  message. Then it removes the folder.
- A refused pair is a nonconformance until the model is fixed; a listed pair that passes fails the run as well.
  Kept: the command, that list, and counts, names and hashes in `docs/vectors.md`. Never a case.

## What it makes harder

- The call rows: syscall vectors hold the VM's memory, 643 MB for 7,576, recorded after a call only by hashes. So a
  case holds the call's footprint, and `verify/` rebuilds each reply with Solana's own code, checked by those hashes.
- The seventh seam changes the six that the standard and `docs/ARCHITECTURE.md` list.
- Account data bytes rest on Agave's source: the vector's input gives them, and its result does not record them.
- A hash claim passes two buffers whose XXH64 collide. Rattle's logic, which the model imports, and the slow kernel's
  recheck add costs per run that were not measured (T0).

## What would change our mind

- A set past 600 s or a session's arena, 280 MB of input at the measured rate: projects run in turn.
- AnTT's `list` extension, a name only at the pin (`antt/crates/antt-native/src/list.rs`), made list data cheaper.
- The vectors licensed for copying: cases could be kept and checked for freshness.

## Sources

- Rattle at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: the files above, and AnTT's `docs/`. The vectors at the
  commits of `verify/vectors/pins`. The [details](0010-check-the-model-on-each-vector-in-antt-details.md).
