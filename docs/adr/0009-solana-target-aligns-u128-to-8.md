# ADR-0009: The Solana target aligns a 128-bit integer to 8 bytes

Status: Accepted, by the owner

## Context

Rattle's `Target` gives the largest alignment of an integer, `int_max_align`, and `int_align` takes the smaller of a
type's size and that value (`rattle/logic/semantics/language/src/Target.antt`). Rattle's x86-64 target sets 16.
Solana's own Rust, built by platform-tools v1.59 from `anza-xyz/rust` at tag `solana-tools-v1.59`, gives the sBPF
target the data layout `e-m:e-p:64:64-i64:64-n32:64-S128` (`sbf_base.rs`), which names no `i128`, so a `u128` is
aligned to 8 (ADR-0004's details give the rustc lines). Twenty files of Rattle's words-level proof are stated for the
x86-64 target's layout (ADR-0004).

## Options

### 8, as Solana's Rust has it
Cost: the twenty tied files cannot be imported unchanged. Under ADR-0004 they are patched, in a numbered patch to the
proof only, of about 400 to 1,000 lines (T0). Layouts match those of every Rust program on Solana.

### 16, as Rattle's x86-64 target has it
Cost: none to the proof's import. A `u128` field in an account that a Rust program also reads would sit at another
offset, a source of misread accounts (HZ-1).

## Decision

8. `int_max_align` is 8 on the Solana target. The words-level proof's tied files take ADR-0004's patch outcome, and
the experiment's target part is not needed; its window part still runs.

## What it makes harder

- A numbered patch to Rattle's proof, which is ours to keep up at each new pin of Rattle.

## What would change our mind

- A patch that cannot stay inside the proof, and so reaches Rattle's backend code: then the fork, by its own ADR.

## Sources

- ADR-0004 and its details file: the tied files, the patch's size, and the rustc lines for `u128`'s alignment.
- `rattle/logic/semantics/language/src/Target.antt` at the pinned commit.
