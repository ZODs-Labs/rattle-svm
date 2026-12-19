# ADR-0005: A call to another program sends and fills the whole input, and a success ends with `finish`

Status: Accepted; ADR-0011 supersedes its input as one static, its layout of offsets, and its rows' input operands

## Context

Rattle judges a program by its trace of system calls and how it ends, not by its memory at the end (Rattle
`logic/guarantees/src/Guarantee.antt:116-133`). A call is two events, a request and a reply, described by a
`SystemCall` row of any functions (`logic/semantics/denotation/src/Platform.antt:55-69`); a crate sees only a
`CallSignature`, from a closed set (`logic/specs/src/SystemCalls.antt:35-79`). On Solana a call to another
program writes back owner, lamports, size and data of each account the callee could write (Agave v4.5.0
`program-runtime/src/cpi.rs:1027-1067`); if anything fails, the whole instruction fails (`vm.rs:478-482`).

## Options

### One call that sends and fills the input
`invoke` sends the program's position, metas, data, seeds and layout, and the whole input twice, as `sends_bytes`
and `fills_bytes` (a reply may fill what was sent: `logic/sep/src/Operations/SystemCalls.antt:258`). Cost: 300
lines of rows. Proof kept. Risk: two input buffers that differ, which the routine refuses. Rules out a split input.

### One call with a new Rattle parameter, sent and filled
Cost: the same rows and a patch of ten clauses, one in Linux's `kinds_for` that must keep `first_and_rest`
true (`logic/linux/host/src/Proofs.antt:87-95`). Proof kept. Risk: a patch for nothing. Rules out nothing.

### Two calls, a send and then a receive
Cost: four events a call, a row that finds its pair in the trace, a backend that fuses the pair. Proof kept for
each call, not for the pair. Risk: HZ-2, as a store between the two is not in the trace. Rules out any between.

### The final state as an exit
Cost: a change to Rattle's guarantee, as an exit sends nothing (`IsExit.sent`, `Guarantee.antt:52-57`). Proof
lost: Rattle's proofs of how a program ends. Risk: our semantics drifts from Rattle's. Rules out nothing.

### The final state as a call compiled to nothing
`finish` sends the whole input and answers 0, as Bare's `silent_report` does. Cost: a few lines and a backend
rule. Proof kept. Risk: HZ-1 if the backend misses a write after it. Rules out such a write.

## Decision

- **Yes: one call, two events**, in Rattle's shapes, and `finish`, as seam S3. The one Rattle patch left is the
  link's: it imports Linux's signatures (`logic/generated/src/Linking.antt:33`, `Prelude/CallNames.antt:12`).
- **`can_answer` forces a reply that fills nothing** (`Platform.antt:66-69`). The row takes `-1`, which no
  validator gives. `0` with the input unchanged would fit too, and changes nothing while no row carries a
  callee's specification; but such a row could then never refuse a success with no effect. A crate pays a
  compare and branch, and an `exit(1)` compiled to Agave's `abort`. A failed call never replies.
- **`finish`, not `commit`**, which names a git commit and, near Solana, its commitment levels. A claim on
  Solana must imply that nothing is asked after a finish, and that a status of 0 ends with one.
- **The design, judged.** Positions name accounts, as `SolAccountMetaV2` does (`cpi.rs:109-113`); the routine and
  Agave check the pointers (`cpi.rs:488-514`); the flags reach Agave, which refuses escalation (`invoke_context.rs:363-377`).
- **Not three events.** Return data is a fourth output, with rows to set and get it (`syscalls/src/lib.rs:2103`).
- **T0, and checked only for form.** AnTT accepts the rows, with its native extensions `nat`, `char` and `string`
  in the trusted base: that catches typing and an `allows` refusing its own `can_answer` reply. The signatures'
  fit to their rows and the `by_updating` regrouping are worked by hand, T0. Vectors (RQ-VER-023) would catch a
  row stricter than Agave, negative examples one looser than meant, a `HasCallAs` proof a drifting signature.
  The departures from Agave are listed as far as reading has gone; the vectors needed are in the details.
- **What can't be said**: the callee's effect within its windows, or each step at which Agave fails the call.

## What it makes harder

- The loader (ADR-0001) must give a read-only layout: once a program changes a size, the input no longer
  says where an account's room ends (`cpi.rs:271-275`).
- The routine (S4) must refuse inputs and layouts that aren't the loader's, and build Agave's structures as the
  row says, where no MIR object is, since Agave writes sizes into them (`cpi.rs:1447`): about 22 KB at the limits.
- A crate can't use `call_rule` for invoke: `buffers_before` holds the input in `outgoing` and `incoming` at once
  (`logic/sep/src/State/Calls.antt:204-205`). It needs `by_updating`, and `idle_rule` or an assumed reply.
- The backend (ADR-0004) must prove or check that `finish` covers the whole input and is the last write to it.
- A claim names a callee by the key bytes its request shows, since a program can overwrite its input's keys.
- Proposed as requirements for the next milestone: negative examples for each row, a `HasCallAs` proof for each signature.

## What would change our mind

- A loader that splits the input into several statics: `invoke` would need a list sent and filled.
- Rattle observing memory at the end, or exits that send buffers: `finish` could be the exit.
- A conformance vector in which Agave changes a byte that the row keeps: the row is wrong.

## Sources

- Rattle at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`, and Agave at tag `v4.5.0`, commit
  `889c59a6add6f8f9ee10aa604d8efd93cd788353`: the files cited above.
- [Details](0005-calls-to-other-programs-and-the-finish-event-details.md): the rows as AnTT text, the cases,
  three worked calls, where the model is looser or stricter than Agave, and the crates read.
