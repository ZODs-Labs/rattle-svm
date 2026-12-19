# ADR-0012: A Solana crate's theorem gets Solana's platform from numbered patches to one copy of the pinned Rattle

Status: Accepted; ADR-0016 raises its patch limit

## Context

Rattle's compiler states a crate's theorem with `rattle/logic/generated`, which gives a call Linux's signature
(`src/Linking.antt`, line 33; `src/Prelude/CallNames.antt`, lines 12 and 13) and `main` Linux's argv and environment,
which `descriptions/`, `statements/` and `glue/` own and list in every program (`descriptions/src/Crate.antt`, lines
230 to 238). Its front end fixes `unix`, `x86_64` and `linux`; its prover gives `x86_64` to MIR's types and states
Linux's verdict alone (details, sections 1 and 2). It refuses a library whose bytes differ from those it was built with
(`known-logic/src/lib.rt`, lines 52 to 76), so every option needs it rebuilt: 45 minutes after a first bootstrap of 4 to
6 hours, on x86-64 Linux (`rattle/README.md`, lines 55 to 62). AnTT resolves a library's imports by its own project
file, refusing two folders of one name and a cycle of mounts (`antt/docs/packaging.md`, 2.2). HZ-2, HZ-6, HZ-7;
RQ-PLAT-001, RQ-PLAT-017.

## Options

### Solana's modules under the names Rattle imports, by mounts

Only a container mount over `/rattle/rattle/logic/linux/signatures` can replace what the generated logic mounts by
relative path. Cost: about 60 lines. Proof: Rattle's kept, about a `RattleLinuxSignatures` that holds Solana's. Risk:
HZ-6, HZ-7, as no check of ours reads the container's mounts. Rules out the input, read as strings, and the target.

### Numbered patches, applied to one copy of the pinned tree

Measured (details, section 7): the signatures' patch, 8 files, 31 lines added and 7 removed. Estimated (T0): the input
from about 350 lines, the target about 45. Proof: Rattle's, rechecked on the patched files. Risk: a patch breaking what
it does not name. Rules out Rattle's Linux tests in the copy once the input is patched, and a compiler shared by both.

### A fork of the generated logic into this repository

Each Rattle library that mounts a forked one names it by relative path, so it is forked too: 9 libraries, 591 files,
131,768 lines, and the bootstrap backend and proof through `compiler/lemmas`, each with Rattle's header and a notice of
change. Proof: kept, ours to carry. Risk: drift from Rattle (HZ-7). Rules out re-pinning without merging by hand.

## Decision

Patches to one copy: the lines that differ are ours, and the copy serves ADR-0004's window experiment too. One copy is
forced: the bootstrap backend reaches the generated logic, so its proof and our crates meet in one folder only.

- **The copy.** A toolchain command archives the pin, applies `toolchain/patches/NNNN-*.patch` after `git apply
  --check`, copies in the leaf libraries of `spec/solana` that the patched logic reads, runs `generate.sh`, and writes a
  manifest: the commit, each patch's SHA-256, each copied folder's and the final tree hash. `check-rattle` is unchanged;
  `run-antt` refuses a copy whose manifest differs from those inputs as they are now, and mounts it at `/rattle`.
- **The layout.** Solana's signatures are `rattle/logic/solana/signatures`, beside Linux's, which the generated logic
  mounts at `../solana/signatures`; the patch gives its project and BUILD files and lists it in Bazel's `stated_logic`
  and the generated logic's deps. Its source stays in `spec/solana/signatures/src`, and projects of ours mount it from
  the copy alone. It mounts nothing that mounts the generated logic. The target and the input follow it.
- **Calls.** One signature for each row of ADR-0005 as ADR-0011 amends it. A `HasCallAs (is_report name)` proof in
  `theory/` fits each to its row (RQ-PLAT-017), `true` for `report`, as host fact `fact_for_call name`.
- **What a crate's theorem takes from the loader**: the input's type and the model `main`'s clauses read; the layout's
  id and type; and what every thread owns of it, which `in_every_program` must list, since a loader's uses must be
  listed in every program (`statements/src/Linking/Launching.antt`, line 114).
- **The target.** The front end takes Solana's Rust: `target_arch` `sbf`, `target_os` and `target_family` `solana`, no
  `unix`, atomics of 8 to 64 bits and pointers. Read-modify-write atomics then reach MIR, and our backend refuses them.
- **The verdict is ours**: `IsVerified solana`, from Rattle's staged checks for `typed`, `loads` and `correct`.
- **Axioms.** A claim's own `axioms:` line must say none (STANDARD, 8); `--allow-axioms Prim.Axiom.ac,Prim.Axiom.lem`,
  which AnTT's seplogic port allows, only lets `antt-core` read a cache. Licence: each patch's header states the change
  (Apache-2.0, 4(b)), and a `NOTICE` here carries Rattle's (4(d)).

Measured: two copies from the same inputs, one tree hash. A crate theorem whose `main` calls Solana's `exit` checks on
the copy on no axiom, with a link on Solana's target (2.3 s, 447 MiB); the pinned tree refuses it for its signatures.

## What it makes harder

- Rattle's compiler, rebuilt from the copy on x86-64 Linux for each version of the patch set, which nothing does yet.
- Every claim rests on the commit, the patches and the copied sources; `check-trusted` must cover `toolchain/patches/`.
- Our verdict, and Solana's known loader: Linux's takes 873 lines for three read-only statics.

## What would change our mind

- Rattle taking signatures and loader as instances, as it takes the target: no patch, and the copy for `generate.sh`.
- A patch set past 500 lines, or one reaching the compiler beyond its target: the fork, with its own ADR.
- A compiler that fails to rebuild from the copy, or takes hours for each version: crates proved by hand only.

## Sources

Rattle `3237c1496bb7566637d2bacf51c67d8c984d4e56`; anza-xyz/rust `solana-tools-v1.59`. ADR-0004, 0005, 0008, 0010, 0011.
[Details](0012-patch-a-copy-of-rattle-for-solanas-platform-details.md): the places, the counts, the experiment's runs.
