# ADR-0015: A program package may import Rattle's logic, and keeps its witness and twins in tests/

Status: Accepted, by the owner

## Context

A program package (seam S6, `docs/seams/program-package.md`) writes its program as MIR in Rattle's syntax and states
its guarantee as Rattle's `IsVerified`, as Rattle's own MIR tests do (`rattle/logic/statements/tests/src/System/Exits.antt`
at `3237c1496bb7566637d2bacf51c67d8c984d4e56`). Both are Rattle's logic: `rattle/logic/semantics/language/`,
`rattle/logic/guarantees/` and the machine's test builders. The row of `programs/` in `docs/ARCHITECTURE.md`'s
dependency table names `library/svm/`, `spec/solana/`, `theory/` and Rattle AnTT library (ADR-0008), not Rattle logic,
and AnTT lets a module import only from the libraries its own project file mounts, nothing reached through them
(`antt/docs/packaging.md`, section 2.2). So `tools/check-layers` would refuse every package's project file. The same
document lists a package's folders as `src/ specs/ proofs/ witness/ broken/`, but `toolchain/check-cases` checks a
folder's `src`, its `tests/src` and the cases below it, and `tools/check-trace` takes a `Verifies` line in AnTT only in
a `tests/` or `proofs/` folder. RQ-PLAT-014, RQ-PLAT-015; HZ-3.

## Options

### Name Rattle logic in the row of programs/, and keep the witness and twins in tests/
Cost: one row and one line of the architecture. No tool changes: a package is laid out as `spec/solana` is, and the
`Rattle logic` part of `tools/check/src/rattle.rs` already holds every folder below `rattle/logic/`. Risk: a package can
mount any part of Rattle's logic, as `spec/` and `theory/` can. Rules out nothing that S6 needs.

### Name Rattle logic, and keep witness/ and broken/
Cost: the same row, and changes to `check-cases` and `check-trace` so that each reads the two folders, with tests and
planted faults. Rules out nothing, at the price of two tools that treat packages apart from every other project.

### Route through theory/
Cost: none to the table, but a module of `theory/` would have to pass on, with `pub use`, every name of Rattle's logic
that a package uses (`antt/docs/packaging.md`, lines 119 and 339): impractical for the names MIR and `IsVerified` need.
Rules out nothing in principle, at that cost.

## Decision

The first option. The row of `programs/` becomes `library/svm/`, `spec/solana/`, `theory/`, Rattle logic, Rattle AnTT
library, and a package's folders are `src/ specs/ proofs/ tests/`: the program, its claim, its proof, and its witness
in `tests/src/` beside its broken twins in `tests/broken/`, each with its reason. One layout for `spec/solana` and
for packages keeps one way to check both.

## What it makes harder

- A package's proof can lean on any of Rattle's logic, so a reviewer reads its mounts, which `check-layers` limits to
  the parts the row names, not to the modules the proof needs.
- A compiled program, once Rattle's compiler is rebuilt from the patched copy (ADR-0012), will need its own form in
  S6, by a later ADR.

## What would change our mind

- A route by which AnTT lets a package reach Rattle's logic through `theory/`: the row would then drop Rattle logic.
- A check that needs the witness apart from the facts in `tests/src/`.

## Sources

Rattle at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: the files above, and `antt/docs/packaging.md`, section 2.2.
`docs/ARCHITECTURE.md`; ADR-0008; seam S6 as written for its first freeze.
