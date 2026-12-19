# ADR-0014: invoke fills only the statics of accounts passed writable, through a patched signature that fills a list

Status: Proposed

## Context

`invoke`'s row (ADR-0005, as ADR-0011 amends it) fills every static of the input, by a store
(`logic/semantics/machine/src/World.antt`, lines 200 to 209, 278 to 282), and a store into a read-only block is the
program's fault (`logic/semantics/memory/src/Memory.antt`, lines 113 to 124). Agave hands the caller a callee's new
data in a region still read-only for the caller (Agave v4.5.0 `program-runtime/src/cpi.rs`, lines 1068 to 1088, 1345
to 1383), only for an account writable in the callee's instruction (lines 1250, 1057), which an account passed
read-only to the caller cannot be (`invoke_context.rs`, lines 363 to 367). No `CallSignature` fits the row
(`logic/specs/src/SystemCalls.antt`, lines 63 to 79, 355 to 361, 434 to 443, 533 to 535). Every Rattle guarantee
promises that no run faults (`logic/guarantees/src/Guarantee.antt`, lines 72, 123 to 125). RQ-PLAT-004, 009, 017, 027.

## Options

### (a1) A Rattle patch: a reply may fill a read-only block
Cost: 22 lines added, 4 removed, measured; then 6 lemmas, the adequacy (`logic/sep/src/Adequate/` and
`Proofs/Adequacy.antt`, 6,702 lines) and a new kind of share proved again, as a call lends only buffers held whole,
which are writable (`logic/sep/src/State/Accessing.antt`, line 110); no other step of Rattle's does. Proof: progress,
adequacy and call rules lost until then (details, 2). Risk: HZ-5 in Rattle's logic. Rules out: nothing; no-fault kept.

### (a2) Every static of the input writable to Rattle
Cost: 3 lines, measured; `regions` keeps Agave's writability. Proof: kept, 182 and 253 declarations, 5 cases. Risk:
HZ-2: `always`, `ensures` and `keeps_limit` still hold of Agave, whose run is a prefix of the model's, but the promise
that no run faults and that a total program ends well is lost for a store into any data the program cannot change.
Rules out: nothing.

### (a2n) Writable to Rattle exactly the data statics of accounts passed writable
Data passed read-only never changes in the instruction, so its static stays read-only and nothing fills it; `invoke`
fills a second list of the layout's, the statics a call may fill. Cost: 32 lines added and 9 removed, measured. Proof:
kept, 184 and 253 declarations, 5 cases. Risk: HZ-2, as (a2) but only for data of an account passed writable that the
program does not own, such as a token account passed to its program. Rules out: data passed read-only in `invoke`'s
event, which the claim reads from the input instead.

### (b1) A signature shape that sends and fills a list, patched into `specs`
Cost: 44 lines added, 4 removed, in `specs` and one clause each in `sep` and Linux's host; the row rewritten to take
its list's start and length (32 lines out, 24 in, 3 facts); its fit, 86 lines, checked; `accepts_invoke`, about 120
lines, written again in the library of signatures, or its tests moved into `allows`; the `Callable` lemma for crates,
about 300 lines, estimated. Proof: `specs`, `sep`, `linux/host`, `generated` and the fit check, and the fit refuses a
planted fault that fills nothing (PF3). Risk: HZ-7, a patch to Rattle's trusted specs, and the compiler rebuilt, as
`stated_logic` holds `specs` and `sep` (`bazel/BUILD.bazel`, lines 58 to 92). Rules out: a list of more than 1,024
statics; the layout's holds at most 4n + 4 for n accounts, 1,024 at 255 (details, 3).

### (b2) Back to one static for the input, reversing ADR-0011
Cost: the loader's statics, placement and conformance reading rewritten. Proof: ADR-0005's signature fits as it is.
Risk: HZ-2, a store into an account's room passes unseen. Rules out: the vectors' regions as Rattle's statics.

### (b3) Nothing
Cost: none. Proof: nothing to keep. Risk: none. Rules out: every program that calls another.

## Decision

(a2n) and (b1), which share no patch. (a2n) keeps the no-fault promise for every account passed read-only, the
program's own account, sysvars and mints among them, for 38 more lines than (a2); (a1) costs Rattle's soundness proof,
and (b2) undoes what the vectors check. Once accepted, ADR-0011's status reads "Accepted; ADR-0014 supersedes its
read-only data of accounts passed writable". With them: an empty static's pointer is 0, as `IsList` asks; the loader's
`spec/solana/src/Layout.antt` fixes the layout's words once; seam S3 is written first (details, 4 and 5).

**What a guarantee says on Solana then.** `always`, `ensures` and `keeps_limit` hold of Agave; "no run faults" and "a
total program ends well" hold but where the program stores into data of an account passed writable that it cannot
change (`program-runtime/src/serialization.rs`, lines 59, 60), which faults in Agave. The control moves to the library,
by a requirement that `library/svm`'s safe interface never makes such a store, in HZ-2's control text. `CLAIMS.md` must
not let "Rattle proves much of the routine memory safety" stand without that exception, nor any claim say that a proved
program never faults (details, 4).

## What it makes harder

- The patch set grows by one; RQ-PLAT-004 and RQ-PLAT-009 are reworded; the library takes a duty the model drops.

## What would change our mind

- (a1) if a claim needs no-fault for accounts passed writable, or Rattle gains a share that only replies may change.
- (b2) if the `Callable` lemma for `updates_list` passes 600 lines or cannot be proved.

## Sources

Rattle `3237c1496bb7566637d2bacf51c67d8c984d4e56`, its paths from `rattle/`; Agave at ADR-0011's commit. ADR-0005,
0010 to 0012. [Details](0014-invoke-fills-only-statics-of-accounts-passed-writable-details.md).
