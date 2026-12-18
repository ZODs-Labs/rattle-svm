# ADR-0002: Two backends, a proved reference and a fast one, sit behind one interface

Status: Accepted

## Context

A backend turns the MIR of a verified program into the bytes of a `.so`. A fault in it is HZ-1: compiled code does
something its source does not, and funds move. Rattle answers the same question for x86-64 Linux with two backends.

- **The bootstrap backend** compiles MIR's own AnTT values, and is proved; "Plain AnTT checks the proof, so it rests
  on no Rattle binary". Every local is in memory, most statements become commands in a small language of words, and
  "One proof takes that language to x86-64" (`rattle/bootstrap/BACKEND.md`). At the pinned commit its source is 37
  files and 4,684 lines, and its proof 156 files and 40,446 lines.
- **The compiler's own backend** is written in Rattle, with presets `dev` and `O3` and a baseline generator that
  "have one ABI, one linker and one theorem" (`rattle/compiler/backend/README.md`). That theorem, `IsCompiledFrom`,
  carries contracts from MIR down to the process (`rattle/compiler/backend/refinement/README.md`). `O3` leaves to
  the baseline generator a function that fails the check of selection, allocation or emission
  (`rattle/compiler/backend/codegen/optimizing/README.md`, What it leaves to the baseline generator).
  `rattle/compiler/backend/` holds 12,699 files and 2,321,953 lines of Rattle and AnTT, proofs included.

What a program costs to run, and its size, depend on the code its backend writes, so that code matters as well as
its proof.

## Options

### One backend, proved, in AnTT

Retarget the bootstrap backend to sBPF. Proof: kept wherever the backend is free of x86. Cost: its code keeps every
local in memory, so programs are larger and use more compute units. Rules out fast output.

### One backend, fast, in Rattle

Retarget the compiler's own backend. Cost: the largest body of code and proof to change, and until its proof is
redone nothing independent checks its output. Rules out an early proved path.

### Two backends behind one interface

A reference backend in AnTT carries the proof. A fast backend in Rattle writes the code that is deployed, and on
every build its output is run beside the reference's on the same inputs, and must do the same. Both take the same
MIR and give a `.so`, and one place chooses between them. Cost: two backends to keep in step. Risk: the fast backend
is only tested, at T1, wherever the comparison is its sole check.

## Decision

Two backends behind one interface. The reference backend comes first, from Rattle's bootstrap backend; how much of
it is kept, and how, is ADR-0004 (open). The fast backend follows, and is held to the reference by comparing the
traces of both on the same inputs, in the format of seam S5.

## What it makes harder

- Every feature lands twice, and a disagreement between the two blocks the build until one is shown wrong.
- A claim about a program built by the fast backend states which backend built it, since only the reference's
  output is covered by the proof.
- The interface between the backends and the rest is fixed early, and changes only by ADR.

## What would change our mind

- ADR-0004 (open) finds that the bootstrap backend cannot be retargeted for a cost we can pay.
- The reference backend's code comes within a few percent of hand-written Rust in compute units and size, so the fast
  one is not worth its upkeep.
- The proof of Rattle's own backend can be carried to sBPF, giving one backend that is both proved and fast.

## Sources

- `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: every Rattle file named above.
- Counts at that commit, run from the checkout's root. Files: `find D -type f | wc -l`; lines:
  `find D -type f -exec cat {} + | wc -l`; with D `rattle/bootstrap/backend/src` (37, 4,684) and
  `rattle/bootstrap/proof/src` (156, 40,446). For `rattle/compiler/backend`, the same with
  `-type f \( -name '*.rt' -o -name '*.antt' \)` (12,699, 2,321,953).
