# ADR-0004: The first backend reuses Rattle's steps from MIR to words and is our own code below them

Status: Accepted

## Context
Rattle's bootstrap backend takes MIR to x86-64 Linux in 37 files (4,684 lines), proved by 156 (40,446). Ours must
reach sBPF v3, and later carry the same kind of proof (HZ-1). By import:

| What a file names (module lists aside) | Backend files | Lines | Proof files | Lines |
|---|---|---|---|---|
| x86 instructions, or the backend's x86 code | 10 | 1,671 | 57 | 16,499 |
| Linux, its runtime or ELF; for the backend also x86's frame and target | 10 | 1,158 | 24 | 5,014 |
| The x86 machine's state | | | 18 | 6,248 |
| Only helpers for arithmetic, bytes and values that live in x86 modules | | | 28 | 9,149 |
| Nothing of x86 or Linux | 15 | 1,819 | 18 | 3,380 |

Most statements become commands of `RattleMini.Words`, whose meaning names no processor; calls, control flow and the
runtime emit x86. Of 12,367 proof lines naming no x86 state, 7,056 are tied; all of it, code included, reaches
Rattle's crates through `build/mounts`, written only by `generate.sh`. sBPF v3 (Agave v4.5.0, sbpf 0.27.0) has 10
writable registers, no flags, high-half multiply, bit counts, atomics or indirect jump, and code at 2^32, past the
words' 2^31 (`Fits`). Frames are fixed, 4,096 bytes a call, up to 63 deep, growing up. Rattle's theorem rests on
142,416 lines of program-level proof; Solana's own: 18,000 to 37,000 (T0).

Terms. Tied: a proof file whose lemmas assume `target ≡ x86_64`, itself or by import. Bridge: our lemma that carries
tied lemmas to the Solana target unedited. Restated: ours, over sBPF's state, by Rattle's reasoning; redone: new, for
our code. Window: places for function items after the read-only data, below 2^31.

## Options
### Fork the backend and replace x86 in place
Copy all 37 files and their proof, then edit. Code: 2,829 lines change. Proof: 5,311 kept, 7,056 moved to our target,
6,248 restated, 20,537 redone, 1,138 of floats dropped; all 39,308 are ours, and the generator is still needed unless
the imports are rewritten. Risk: medium: cheap edits keep x86's shape (an image address per frame, six argument
registers, a red zone). Rules out: taking Rattle's fixes by re-pinning.
### An abstract instruction set inside Rattle's backend
Patch Rattle's bootstrap through one interface of 300 to 700 lines (T0; x86's has 218 lines of types, 442 of meaning),
prove x86 against it (12,529 proof lines kept, 6,248 restated, 16,499 reworked: 22,747 patched), then sBPF's side:
2,829 lines of code, 20,537 of proof redone. Risk: high: each version must bootstrap Rattle, four to six hours on
x86-64 Linux with 32 GiB. Rules out: a small patch set.
### Our own code from the words language down
Reuse the 15 files that make words, commands and data (1,819 lines); write ours below (x86's: 2,829); restate 6,248
proof lines, redo 20,537. The words-level proof is imported (5,311 as they are, 7,056 by bridges), patched (418 to
1,000 lines of Rattle's proof, T0, checked by AnTT alone) or forked (1,819 and 12,367 copied); all need the generator
and a layer change, or a fork rewrites 73 imports. Risk: medium. Rules out: x86's shape, new words without a patch.

## Decision
Our own code from the words language down, with calls, frames and the runtime in sBPF's shape. The words-level proof
is imported, else patched, else forked; a fork needs its own ADR and keeps Rattle's licence headers. Importing leaves
7,130 to 14,186 lines with Rattle; the new proof is the same in all three. In this order:
1. Next milestone, by reading: the Solana target's `u128` alignment. 8 matches Solana's Rust and sends the tied files
   to the patch; 16 keeps import open, with layouts that differ from Rust programs'.
2. The owner's change to the layer table: `compiler/proof/` imports Rattle's bootstrap proof, which mounts the x86
   model and its Linux, threads and x86 proofs. The experiment can't land before it.
3. The experiment's window part; its target part only if the alignment is 16.

Also decided: S1 is `RattleMini.Words`; S2 and S4 are ours. Function items take the window, and a call through a
pointer adds 2^32 less its start, 3 slots (RQ-COMP-006). Nothing a reference or function pointer can name sits at
address 0 (RQ-COMP-007). Frames: our own stack in `r9`, growing down as `frame_top` assumes, checked in 4 slots.
Atomic loads and stores of up to 8 bytes are one instruction each; read-modify-write atomics, floats, writable statics
and thread locals are refused; the target needs `max_atomic_size` 8. `generate.sh` runs on a clean copy; it, its lock
and the project files are trusted.

## What it makes harder
- Our proof below the words: 26,785 lines on x86's count, 8,669 of them in `Control/`, then the program level.
- What sBPF lacks (a product's high half, bit counts, 128-bit division) takes several instructions each.

## What would change our mind
The experiment, in `compiler/proof/` after `generate.sh` runs on a copy: 600 to 1,200 AnTT lines, 1 to 2 weeks (T0).
- Window: prove `Fits` for read-only items above 0 and functions in the window, and our link and call lemma that a
  descriptor's word plus the shift is the entry. Pass: the window stays. Fail: patch `Meaning` and `Scene` to give
  function items real addresses, or fork if that reaches the backend's code.
- Target: a bridge for each tie, stated for every type and value, carrying one lemma each of `Encodings/Arrangement`
  (layouts), `Objects/Layouts` (`max_type_size`), `Encodings/Leaves` (byte order) and `computed_gives`
  (`has_intrinsic`). The 20 files reach `x86_64` only through these, so the four bridges are the import's whole cost.
  All four general and smaller than the patch: import. Else patch, or fork if it can't stay in the proof.
- Outside it: a processor-free layer in Rattle below the words would make the abstract instruction set cheaper.

## Sources
- Rattle `3237c1496bb7566637d2bacf51c67d8c984d4e56`: `rattle/` (`README.md`, `bootstrap/`, `logic/`, `compiler/`).
- anza-xyz/sbpf `v0.27.0` `src/`; anza-xyz/agave `v4.5.0`; anza-xyz/rust tag `solana-tools-v1.59`.
- [Details](0004-first-backend-from-the-words-language-down-details.md): commands, symbols, outcomes.
