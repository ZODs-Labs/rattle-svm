# ADR-0001: Solana is a platform of Rattle, as Linux is

Status: Proposed

## Context

Rattle states what a verified program guarantees as one record, `IsVerified target limits system_calls loader
crates main claim` (`rattle/logic/guarantees/src/Verified.antt`). Four of its arguments describe where it runs:

- A `Target` (`rattle/logic/semantics/language/src/Target.antt`) gives pointer size and alignment, byte order,
  atomics, page size, and whether there are system calls, mapping, threads and thread locals; every target has a
  `report` call. `limits` holds only `max_type_depth` (`rattle/logic/semantics/language/src/Limits.antt`).
- `system_calls` maps a name to a `SystemCall` row (`rattle/logic/semantics/denotation/src/Platform.antt`). A call's
  buffers follow from its operands, plus a header and a list that it loads first. Every row must allow a reply that
  fills no buffer (`can_answer`), and `exits` is only for a call that really ends the run.
- A `Loader` gives the linked program its input as more statics (`may_give`, `statics`, `exports`). The claim must
  hold for every input that `StartsWith`: one that `may_give` allows, from which the linked program can start with
  room for the loader's statics beside its own; one such input must exist (`IsCorrectForAllInputs`, `Verified.antt`).

Linux is the one platform that Rattle ships (`rattle/logic/semantics/README.md`, Big ideas). At stake are HZ-2, a
guarantee true of our model and false of Solana, and HZ-6, a guarantee read as saying more than it does.

## Options

### Solana as a platform

Give `IsVerified` Solana's own target, limits, call table and loader, as `rattle/logic/linux/` does for Linux. Cost:
the model in `spec/solana/`; Rattle's semantics, logic and proved optimizer are kept. Risk: see What it makes harder.

### A Solana library on Linux or on the bare platform

Describe Solana's calls as foreign functions. Each foreign contract becomes an axiom, and one false axiom voids every
guarantee (`rattle/docs/THREAT_MODEL.md`, With foreign code), and the backend's theorem leaves out foreign code
(`rattle/compiler/backend/refinement/README.md`, The theorem). Rules out contracts about the trace of calls.

### Our own semantics apart from Rattle

Prove programs at the level of sBPF, without Rattle's MIR. Loses Rattle's program logic, contracts and proved
optimizer, which would have to be written again. Rules out reuse of Rattle beyond its syntax.

## Decision

Solana is a platform. `spec/solana/` gives `IsVerified`:

- a target for sBPF v3: 64-bit pointers, as an address is a 64-bit register plus an offset (`doc/bytecode.md` of
  `anza-xyz/sbpf`: Registers; Memory Load and Store); little-endian, as Agave writes the input with `to_le`
  (`program-runtime/src/serialization.rs`) and sbpf loads in the host's order (`src/memory_region.rs`, lines 677
  and 717, `ptr::read_unaligned`); and no threads, mapping or thread locals;
- a loader that gives the serialized accounts and instruction data as statics in a validator's layout, read-only
  wherever a validator maps them so, as for data the program may not change (`create_memory_region_of_account`,
  in `serialization.rs`); a `Static` has a `writable` field (`rattle/logic/semantics/language/src/Syntax.antt`);
- a call table in which a program's whole effect is three events: the log event, the invoke event and the finish
  event. How the invoke event and the finish event fit Rattle's rows is ADR-0005 (open).

A contract on `main` then covers every instruction and account list that the loader admits and from which the
linked program can start, one account passed twice included.

## What it makes harder

- `inputs()` (`rattle/library/core/src/operations.rt`) points to six pointers, Linux's shape, and its rule
  `inputs_points` (`rattle/logic/statements/src/Io/Inputs.antt`) is about Linux's `Inputs`: ours needs a rule or patch.
- "A call always exits or never does" (`rattle/logic/semantics/README.md`, Not modeled). If a call to another
  program can either return or end the run, one row cannot say so. ADR-0005 (open) settles this from Agave's source.
- The backend's theorem allows a stack overflow at any call, so a program that overflows at once meets any contract
  (`rattle/docs/THREAT_MODEL.md`, What a verified build guarantees). "Can always" guarantees do not reach the bytes.
- Open for the next milestone: sources for no threads, mapping or thread locals; whether every host of sbpf is
  little-endian, as only its JIT is limited, to x86-64 (`src/lib.rs`, line 43); and whether sBPF, with no atomic in
  `doc/bytecode.md`, meets what `Target.antt`'s notes trust: `max_atomic_size` at least 4, each one-step atomic one
  instruction; a page size the backend checks at entry (`rattle/logic/semantics/README.md`, Big ideas).

## What would change our mind

ADR-0005 (open) finds that calls to other programs need a change to Rattle's semantics; our loader's statics need
a patch to Rattle larger than the platform itself; or AnTT cannot check the platform on any machine we can use.

## Sources

- `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: every Rattle file named above.
- `anza-xyz/sbpf` at `f2645a677fbdf16f7e9724a9e3518a85e1678da9`: the files named above.
- `anza-xyz/agave` at tag `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`: the file named above.
