# ADR-0016: Solana's input takes Linux's place in the copy, and `main` owns the statics a reply may fill

Status: Accepted, by the owner

## Context

No crate on Solana holds its input: the counter (RQ-PLAT-014) cannot read or write its account. Programs are compiled
Rattle (ADR-0019), and the compiler states each `main`'s contract as `main_function claim lock_limit`
(`compiler/proving/statements/src/entry.rt`, lines 172 to 174) and gives the input's static the id 2001
(`compiler/base/src/item.rt`, lines 91 to 95). Rattle starts each static as a share that every thread only reads
(`logic/statements/src/Linking/Starting.antt`, lines 142 to 171), and lists Linux's input type alone for that id
(`logic/descriptions/src/Crate.antt`, lines 230 to 237). RQ-PLAT-029, 031, 032, 035; HZ-2, HZ-3, HZ-7.

## Options

### R: Solana's input in Linux's place, and `main`'s contract owns the statics a reply may fill
Patch 0004 puts spec/solana's loader core in the copy, Solana's type and meaning in Linux's place in the listing, its
marking rule, `input_uses` and the link's premise, and a starred `requires` of the input in `main_function`, which the
start gives when the loader's flag says so. 301 lines, measured on a copy with theory/host sharing the layout (details,
1): `descriptions`, `contracts` and `generated` check; `statements` has `builtins_earn` and three spots left, and
`glue`, `linux/host` and theory/host wait on them. Writes in place; S3, ADR-0014's (a2n) and RQ-PLAT-032 stand. Risk:
HZ-7. Rules out: ADR-0012's 500 lines, and maybe the compiler as it is (details, 7).

### RR with W2: every static readable, and the runtime routine copies
RR, 101 lines measured, leaves `main`'s contract and the compiler alone; W2's buffers are copied with `sol_memcpy_`: at
least 20 compute units a static per `invoke`, data capped at the heap (32 to 256 KiB), Agave's state resting on a
trusted copy (T1), and ADR-0014's (a2n), S3, RQ-PLAT-032 and S4 rewritten, 450 to 600 lines. Rejected.

### W3: an invariant in the share
About 30 lines, stores through atomics. Rejected: HZ-3, as no claim can tie a stored value to the input's.

### Beside Linux's input, as this record first proposed
Measured in four rounds, but it leaves `main_function` as it is, so no compiled program writes. Rejected.

### Where the core lives: (a) the copy alone, or (b) mounted on the checkout too
(a): check-vectors verifies the copy twice, 11.9 s each, for one 10.1 s check of the checkout, and each check of
spec/solana waits for a new copy, 47 to 71 s, and pin. (b): a plain mount fails in the read-only checkout; a `tmpfs`
over `logic/`, root's with mode 755, its 25 entries and the core bound read only, works (details, 8).

## Decision

R, as the owner chose it: "In place, as patches". Solana's input takes Linux's place in the copy at id 2001, with
Solana's layout type and meaning; `main` owns, whole, each static a reply may fill, the data of accounts passed
writable among them, and every thread reads a share of the layout and the rest. Every change to Rattle, its compiler's
included, is a numbered patch to the copy; no fork. The core lives by (b), the Tech Lead's choice: its project file
moves here, checked by copy-rattle and run-antt, about 30 lines, and the layer table gains spec/solana/inputs, which
imports only Rattle libraries below descriptions. Patch 0004 follows InputsLoad's 0003; the core moves once that lands.

| 0001 | 0002 | 0003 | Target | 0004, R | The set, by `git apply --numstat` |
|---|---|---|---|---|---|
| 38 | 48 | 16 | about 45 | 301 measured, 50 to 75 to come | 498 to 523, and a compiler patch if one is needed |

Open, measured later: first, after the bootstrap, whether a compiled `main` carries the owning contract by an exact
source `requires*`, else a compiler patch; `builtins_earn`'s lemma, 15 to 25 lines; three spots, under 10;
`solana_starts`, 600 to 700.

## ADR-0012 amended

- The trigger of 500 lines becomes 1,500 for the whole set, counted as `git apply --numstat` counts.
- A change to Rattle's compiler is allowed as a numbered patch of its own, of one concern, its reason at its top.
- Each patch is written so that it could be offered upstream; offering it is the owner's call.
- Reopen if the set passes 1,500 lines, an upstream move takes over a day to rebase onto, or upstream offers the same.
- ADR-0012's status reads "Accepted; ADR-0016 raises its patch limit".

## What it makes harder

- Each change to the core rebuilds Rattle's compiler, as the core is in `stated_logic` (`bazel/BUILD.bazel`, lines 58
  and 59): 45 minutes on x86-64 Linux (ADR-0012), hours under emulation here, where the bootstrap had not ended its
  first stage in 50 minutes. So the core changes rarely, in batches.
- A hand proof of `main` changes shape, a store can reach ADR-0014's exception, and Linux's programs cannot link.

## What would change our mind

- A compiled `main` that cannot carry the owning contract without a compiler patch past 1,500 lines in all.
- Upstream Rattle letting a platform give `main` its input: patch 0004 shrinks.

## Sources

Rattle `3237c1496bb7566637d2bacf51c67d8c984d4e56`, paths from `rattle/`; Agave v4.5.0; ADR-0011, 0012, 0014, 0017,
0019; [details](0016-solanas-input-takes-linuxs-place-and-main-owns-what-a-reply-may-fill-details.md).
