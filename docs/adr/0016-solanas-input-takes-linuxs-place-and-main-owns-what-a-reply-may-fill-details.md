# ADR-0016, details: Solana's input in the copy, measured

Paths in Rattle are from `rattle/` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`, and in Agave from its root at
v4.5.0, `889c59a6add6f8f9ee10aa604d8efd93cd788353`. Patch lines are counted as git counts them (`git apply
--numstat`), lines added and removed, blank lines among them: patch 0001 is 38 lines and 0002 is 48.

## 1. How it was measured

Each round was one heavy job under `heavy timeout 600`, a script that put its files in the worktree for that run only
and took them out again: a measurement patch as `0003`, after 0001 and 0002; `spec/solana/inputs/src`, spec/solana's
loader core word for word but for imports that name `RattleSolanaInputs`, with the values in section 4 added to its
`Loader`; `inputs` in `copied_libraries` and its native extensions in `tools/allowed-native-extensions.txt`; and an
edit of theory/host's loader and project file and of spec/solana's layout id. It made a copy with
`toolchain/copy-rattle`, in 47 to 71 s, pinned it for the run, and ran `antt check --no-cache --allow-holes src`
through `toolchain/run-antt` on each library named below. With holes allowed, a declaration whose body is refused
stands by its signature, so what uses it is still checked. Each library's own log, the patches, the scripts and the
timing and mount logs that section 8 names are kept with the measurement, outside this repository.

| Round | What it measured |
|---|---|
| 1 to 4 | Solana's layout beside Linux's input, with a stub meaning; W1's plumbing in rounds 3 and 4 (this record's earlier version) |
| r1 | Solana's input in Linux's place, with the real meaning and `main`'s contract owning the input; Rattle's loader with no input removed |
| r2, R | As r1, with a flag for whether a loader gives `main` the input, so Linux's loader and the bare one still check |
| r2, RR | Solana's input in Linux's place, every static readable, `main`'s contract as it is |

In r1 and r2 theory/host's loader shares the layout at id 2001 with the meaning of section 4, its uses are Rattle's
`input_uses`, and its start is a hole that stands for the lemma of section 5.

| Library on the copy | r1 | r2, R | r2, RR |
|---|---|---|---|
| `solana/inputs` | 159 declarations | 159 | not run |
| `descriptions` | a missing import | 842 | 839 |
| `contracts`, its tests | 1,013; 8,401 | 1,013; not run | not run |
| `generated` | through descriptions | 910 | 910 |
| `statements` | through descriptions | `builtins_earn` and three spots, below | `builtins_earn` alone, below |
| `glue`; `linux/host`; theory/host | through descriptions, and theory/host a missing import of its own | 355; 224; 15, through `builtins_earn` | the same |
| `linux/host`'s tests | through descriptions | not run | 105, through `builtins_earn` |
| `statements`' tests | 23 modules refused | 22 modules refused | 18 modules refused |
| `typing`, `foreign`, `checker`, `futures`, `swapping` | 2,116; 24; 4,293; 71; 419, through descriptions | not run | not run |

What r2 left:

- `builtins_earn` (`logic/statements/src/Linking/Marking.antt`, line 85), in both: the rule that marks the input's
  type `Sync` asks Rattle's `hlevel` to show the meaning threadless, which it does by shape for a definition that
  computes, but the meaning walks the input's statics by cases, and one so defined needs a lemma
  (`logic/types/src/Rules/Threadless.antt`, lines 4 and 5). Restating the walk over indices, which `hlevel` reads, or
  adding the lemma: 15 to 25 lines, estimated.
- In R alone: `given_by` already names a function of the link (`logic/statements/src/Linking/Closing.antt`, line 85),
  so the flag's function needs another name; and in `runs_main` two steps leave an argument of `given_apart`
  undetermined (`Linking/Main.antt`, lines 222 and 253), which the form that round 4 used may set. Under 10 lines, not
  run.
- `statements`' tests: Linux's test hosts no longer agree with the listed input type (18 modules in RR), and in R the
  `main` that each of 15 modules proves against `main_function` is refused (r1, where the meaning was opaque for a
  missing import but its place in the contract was not: `Accounts/Guards`, `Accounts/Handles`, `Dyns`,
  `FunctionPointers`, `ImpliedBounds`, `Specs`, `System/Input` and 8 more; r2 stopped earlier in R). None of this
  repository's checks needs them: theory/host's tests import `InStages` alone, which they do not touch.

`linux/host` checks in R and RR but for `builtins_earn`, so `RattleLinuxHost.Statics.array_laid_out` and the eight
lemmas that the InputsLoad patch makes public stay importable: Linux's loader keeps its statics and its start, and
gives a crate no use of the input (10 lines changed).

## 2. What the patches change

| File | RR | R adds |
|---|---|---|
| `bazel/BUILD.bazel`; `logic/solana/inputs/` project and BUILD files | 32: the core in `stated_logic`, mounting guarantees, integers, Linux's inputs, machine, language and ownership | |
| `logic/descriptions/` project and BUILD files, `src/Io.antt`, `src/Io/SolanaLayout.antt` | 44: the mount and the meaning | 17: what `main` owns |
| `src/Crate.antt`, `src/Linking/Marking.antt`, `src/Io/Inputs.antt`, `statements/src/Linking/Agreeing.antt` | 15: Solana's type in Linux's place in `in_every_program`, its marking rule, `input_uses` and the link's premise | |
| `logic/linux/host/src/Loading.antt` | 10: no use of the input | 1: the flag |
| `logic/descriptions/src/Linking/Main.antt` | | 13: `main_function`'s callable with a starred `requires` of the input |
| `logic/contracts/` and its tests | | 56: the start's formula, `with_given` and its lemmas |
| `logic/statements/src/Linking/` `Launching`, `Starting`, `Executable`, `Closing`, `Main` | | 113: the flag, the start's formula, the link's third mark, `runs_main`'s premise and its three branches |
| Measured | 101 | 301 in all |

Not written in either, estimated: the claim's types for a compiled program, 25 to 40 lines, since `generated` and
`glue` state a `main`'s claim over Linux's `Inputs` and `started_with` (`logic/generated/src/Source/Main.antt`, lines
12 and 19; `Source/Claims.antt`, lines 23 and 125; `Logic/Special.antt`, lines 19 and 44; `logic/glue/src/Logic.antt`,
lines 26 and 109; `glue/src/Proofs/Claims.antt`), which the compiler cites by name
(`compiler/proving/statements/src/entry.rt`, lines 83 and 132); and section 1's fixes.

## 3. The patch set against ADR-0012's limit

| Patch | RR | R |
|---|---|---|
| 0001, 0002 | 86 | 86 |
| 0003, InputsLoad's: eight lemmas of `linux/host` made public | 16 | 16 |
| ADR-0012's target patch | about 45 | about 45 |
| 0004, this record's: measured | 101 | 301 |
| 0004: `builtins_earn`, R's fixes, the claim's types | 40 to 65 | 50 to 75 |
| In all | 288 to 313 | 498 to 523 |

R, which the owner chose, passes the 500 lines that ADR-0012 allowed before any change to the compiler, and section 7
finds one likely; ADR-0016 raises the limit to 1,500 for the whole set and lets a compiler change be a numbered patch
of its own. A compiler patch, if one is needed, comes on top of the 498 to 523.

## 4. The meaning, stated

In `logic/descriptions/src/Io/SolanaLayout.antt`, beside Linux's `inputs_type`, which it replaces in the listing
(`logic/descriptions/src/Io/Inputs.antt`, lines 98 to 106). RR's, as r2 checked it but for `builtins_earn`:

```antt
-- Each static from the one `k` places after the first on, readable at its start.
abbrev pub fparts : Placed → (held : List Part) → (k : ℕ) → Formula
fparts _ [] _ = ftrue
fparts z (one ∷ rest) k =
    freadable (part_concrete one) [] (start_at z.1 k) (part_value z.1 z.0 (parts z.0) one) ⋆ fparts z rest (suc k)

-- The input observed as the model that `main`'s claim reads, the layout at `p` readable, and its statics.
abbrev pub flayout : Pointer → Formula
flayout p = fsome Placed λ z.
    fobservation (λ π. started_in π ≡ model_of z.0)
    ⋆ freadable (layout_concrete z.0) [] p (layout_value z.1 z.0)
    ⋆ fparts z (parts z.0) 0

abbrev pub solana_layout_type : Name → Definition
solana_layout_type _ = record { owned = λ _ _. ffalse; lent = λ _ _. flayout; pinned = none }
```

`Placed` is an input that the loader may give with one start for each of its statics (`IsPlaced`). One `fsome` binds
the input and the starts, and the layout's value holds exactly those starts, so every static the share holds lies
where the layout points, as Linux's `finputs` ties its bounds to its strings (lines 98 to 103). The core gains the
values, about 50 lines in `spec/solana/inputs/src`, outside the patch: `part_concrete`, `part_value`,
`layout_concrete` and `layout_value` read the constants that the loader already builds, each pointer the start of the
static it names. R's meaning makes `fparts` hold each static that a reply may fill whole when `main` owns it, and
gives `main` `ffillable`: in one `fsome`, the layout's static at `p` (`is_static_at`, id 2001), the layout readable
there, and every static it points to, those that a reply may fill whole.

## 5. The start, stated and costed

For RR, the field `KnownLoader.starts` (`logic/statements/src/Linking/Launching.antt`, lines 98 to 106) for
theory/host's loader, as r2 left it a hole:

```antt
pub solana_starts :
    ⦃R : Resources⦄ ⦃S : Setting⦄ (P : Program) (placement : Placement P.declarations.target) (input : Input)
    → solana_loader.may_give input ≡ true
    → P.declarations ≡ S.declarations
    → Sees (sharing_crate solana_sharing).exports
    → ended_with 1 (model_of input) ∗ statics_bytes P placement (solana_loader.statics input)
      ⇛ mean (fstatics solana_sharing.entries)
```

In words: from the bytes that the loader placed for an input it may give, and the model the run started with, the
start makes the layout's share, which every thread holds. R's ends in `with_given (some ffillable) (mean …)`. Linux's
is 37 lines (`logic/linux/host/src/Loading.antt`, lines 359 to 395) on 458 lines of lemmas (`Statics.antt`) and 148 of
its inputs' start (`logic/statements/src/Io/Inputs.antt`). Solana's walks 2 to 1,024 statics of three shapes: each
reads as its value once placed, through `placed_static_points` (`logic/contracts/src/Proofs/Loading.antt`, lines 489
to 517), 200 to 250 lines; the layout's value, 100; the walk, 80; the observation and the share, 60; theory/host's
loader, 30. About 500 to 600 lines for RR, and 600 to 700 for R, which splits the walk by `is_fillable` (read-only
statics come as half shares, writable ones whole: `placed_static_points`). The first two rows prove that each static's
first value encodes, which `InputsLoad`'s proof needs too.

## 6. Writes

The owner chose R. W2 and W3 are kept here with their costs, rejected.

**W2, with RR, rejected.** The input stays read-only to Rattle. `finish` sends, and `invoke` sends and fills, buffers
that the program owns, which the runtime routine copies into the input and back by `sol_memcpy_`, at max(10, n / 250)
compute units for n bytes (`syscalls/src/mem_ops.rs`, lines 3 to 10; `program-runtime/src/execution_budget.rs`, lines
239 and 256): at least 20 a static per `invoke`, 20,480 for 1,024 statics, 2 for each 250 bytes past 2,500, 83,886 for
10 MiB; `invoke` itself costs 946 (line 21), and an instruction has 200,000 by default (line 31). The buffers live in
the heap, 32 KiB unless the transaction asks for more (`solana-program-entrypoint` 3.1.1, which Agave locks,
`src/lib.rs`, line 39), 256 KiB at most (`execution_budget.rs`, line 35). What changes, estimated: ADR-0014's (a2n)
reversed, the input's statics read-only again, 10 lines in the core; S3's `invoke` and `finish` rows and their duty,
40 lines of S3 and 80 to 120 of `spec/solana`; `theory/fits` proved again for them, 100 to 150; S4 and the routine's
copies, failing the instruction where a buffer of data the program cannot change differs (`can_data_be_changed`,
`program-runtime/src/serialization.rs`, lines 59 and 60), 100 to 150 lines and their tests; the library's buffers,
about 100. About 450 to 600 lines here, none in a patch. Data passed read-only stays read-only, as no buffer stands
for it. A guarantee on writes speaks of the buffers in the finish event, and that Agave reads back their bytes rests
on the routine, tested at best (T1), where today the event is the input's own bytes under RQ-PLAT-032. ADR-0014's
exception moves from the store to the copy, and stays.

**R, chosen.** `main` owns each static that a reply may fill, whole, and writes it in place. S3, ADR-0014 and
RQ-PLAT-032 stand, but ADR-0014's exception becomes reachable by proved code: a store into the data of an account
passed writable that the program does not own is defined in the model and faults on Agave, so RQ-PLAT-031's duty on
the library carries all of it.

**W3, rejected.** A share may keep an invariant (`finvariant`, `logic/ownership/src/Formula.antt`, line 101), as
Rattle's atomics do (`docs/BY_HAND.md`, line 426). Cost: about 30 lines more in RR's meaning, an invariant on each
static that a reply may fill, and the library's stores through atomic accesses, which sBPF has for loads and stores
but not read-modify-write (`spec/solana/src/Target.antt`, `has_fetch`). Risk: HZ-3, as a share is every thread's, so
between a load and a store nothing says that a static still holds what was read; no claim ties a stored value to the
input's, and the counter's cannot be proved.

## 7. Compiled programs

The compiler states every crate's `main` contract as `main_function claim lock_limit`
(`compiler/proving/statements/src/entry.rt`, lines 172 to 174; `logic/glue/src/Logic.antt`, line 27;
`logic/generated/src/Source/Main.antt`, line 21), and the verdict checks `HasMain` by `refl`
(`compiler/proving/prover/src/verdict/staged.rt`, line 340). It gives the input's static the id 2001
(`compiler/base/src/item.rt`, lines 91 to 95) and plans `input_uses` and a static header for a crate that names it
(`compiler/proving/goals/src/plan/host.rt`, lines 41, 42 and 102; `compiler/proving/prover/src/layouts.rt`, line 317),
the header by id alone (`logic/guarantees/src/Typed.antt`, line 28). RR changes none of these. R changes
`main_function`'s meaning, and the shape of a `main`'s proof follows its contract: a function with any starred clause
ends by a `starred_result` (`docs/BY_HAND.md`, line 156), and r1 refused the `main` of 15 test modules of
`statements`, each proved against the contract before it. The compiler picks the shape from the function's source
(`compiler/proving/statements/src/functions/summarizing.rt`, line 102;
`compiler/proving/proof-terms/src/resources/starred.rt`), so a compiled `main` would be proved as plain against a
starred contract, unless the compiler learns that Solana's `main` owns the input or a program's `main` writes that
`requires*` in its source and its description matches the patched contract exactly. Neither is measured: the compiler
runs only on x86-64 Linux, and a bootstrap of it under emulation, run for other work, had not finished its first stage
after 50 minutes. The source `requires*` is measured first, once that bootstrap finishes; a compiler patch is written
only if it fails.

## 8. Where the core lives

Descriptions can mount only a library that does not mount descriptions, so the type's library is the loader core, and
once descriptions mounts it from the copy every project that reaches both must mount it from there too
(`antt/docs/packaging.md`, line 345). spec/solana's modules stay, re-exporting the core's names, about 60 lines. The
move comes after the InputsLoad work in theory/host and spec/solana's loader files has landed.

- **(a) The copy alone.** spec/solana, theory/ and the vectors check only on the copy. `toolchain/check-vectors` sets
  `RATTLE_COPY`, and `run-antt` verifies the copy at each of its two calls: 11.9 s for the copy's tree against 10.1 s
  for one check of the checkout, so about 14 s more a run (`logs/timing`, two runs each, `toolchain/tree-hash` and
  `toolchain/check-rattle`). Every check of spec/solana waits for a remade copy and a new pin.
- **(b) The core mounted on the checkout too, which the Tech Lead chose.** A mount at the copy's path alone fails:
  Docker cannot make its mount point inside the read-only checkout (`logs/mount/plain.log`, exit 125). A `tmpfs` over
  `logic/`, each of its 25 entries bound read only at its place and the core bound at `solana/inputs`, works on the
  pinned checkout (`logs/mount/shadow.log`): relative mounts resolve, and the checkout and every entry stay read only.
  The `tmpfs` is root's, mode 755, so `run-antt`'s user cannot write it; root could (`shadow-root.log`), and mounted
  `readonly` nobody can (`shadow-ro.log`). The core's project file has to come from this repository then: today patch
  0004 would give it and `check_library_project` checks it (`toolchain/copy.sh`, lines 25 to 60); under (b)
  `spec/solana/inputs` holds it, `copy-rattle` copies it with the sources and checks it as now, `run-antt` runs the
  same check before it mounts it, and the manifest, which hashes each copied library's `src` (`copy.sh`, lines 63 to
  73), hashes it too. On the checkout git alone tracks the mounted core, as it does spec/solana today. About 30 lines
  in `run-antt` and `copy.sh` with their tests; RQ-VER-066 changes.

In both, `toolchain/copy.sha256` changes with each change to the core: on master 10 commits changed the core and 4 the
pin (`logs/churn.log`). The layer table gains a row, with a note that patch 0004's descriptions imports it, as patch
0001's generated logic imports spec/solana/signatures:

| Folder | Layer | May import |
|---|---|---|
| spec/solana/inputs/ | specification | Rattle logic below descriptions: guarantees, integers, Linux's inputs, machine, language, ownership |

`stated_logic` is what the compiler states verdicts with, and editing one of its libraries rebuilds the compiler
(`bazel/BUILD.bazel`, lines 58 and 59), through the hashes it embeds (`compiler/proving/logic-hashes/BUILD.bazel`).
The meaning reads `Input`, `Model`, the serialization, the layout and the loader's statics, so all of the core but
`Limits` (12 of its 1,085 lines) and, once split out, the placement half of `Loader` and `Target` must be there; the
type and meaning alone cannot. A rebuild takes 45 minutes on x86-64 Linux after a first bootstrap (ADR-0012, from
`rattle/README.md`, lines 55 to 62), and hours under emulation on this repository's machines, where a bootstrap had
not finished its first stage after 50 minutes; how long exactly is not measured. So the core changes rarely, and in
batches.

## 9. The requirement proposed

A row for `docs/assurance/REQUIREMENTS.md`, proposed and not yet entered, at T0: "Rattle's listing shall give the
input's static 2001 Solana's layout type; `main` shall own each static a reply may fill, whole, and every thread shall
read a share of the layout and of every other static; proved by `solana_starts`."

## 10. What this does not show

- `builtins_earn`'s fix, R's three fixes and the claim's types are not written; the starts lemma is a hole.
- Whether the compiler proves a compiled `main` against R's contract, or against RR's unchanged one with the input's
  share: no compiler ran.
- `typing`, `foreign`, `checker`, `futures` and `swapping` ran in r1 only, where everything stopped at descriptions;
  with the read share alone (round 2) they checked: 2,116, 24, 4,293, 71 and 419.
- The estimates of sections 3, 5 and 6 rest on reading, not on written code.
