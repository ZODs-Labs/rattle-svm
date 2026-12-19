# ADR-0012 details: what wires a crate's theorem to Linux, the copy that changes it, and the experiment

Worked material for [ADR-0012](0012-patch-a-copy-of-rattle-for-solanas-platform.md). Rattle is at
`3237c1496bb7566637d2bacf51c67d8c984d4e56`; paths start at its `rattle/` folder unless they start with `antt/`.
Solana's Rust is `anza-xyz/rust` at tag `solana-tools-v1.59`, commit `96d65bc2274905d78759be45f7be7389411dfbae`,
written `rust:`. Everything was read at those commits. Section 9's runs were made once each with the toolchain's AnTT
build (`toolchain/README.md`, build 5), on linux/arm64 with 6 CPUs and 16 GiB.

## 1. What names Linux or x86 in the logic that states a crate's theorem

`rattle/logic/generated` is the library the compiler states a crate's theorem with (`src/Linking.antt`, line 4).
Its project file mounts `RattleLinuxInputs` and `RattleLinuxSignatures` (`antt-project.json`, lines 11 and 12), and
it mounts `descriptions/`, which mounts `RattleLinuxInputs` too. In the stated logic, the libraries that
`bazel/BUILD.bazel` builds into the compiler (lines 35 to 86), these name Linux or `x86_64`:

| Where | What | Kind |
|---|---|---|
| `generated/src/Linking.antt`, lines 33 and 145 to 151 | `system_call_uses` takes a call's signature from Linux's `signature_of`; a name with none gives no use, so its function has no proof | Signatures |
| `generated/src/Prelude/CallNames.antt`, lines 12, 13 and 34 to 64 | `IsKnownCall`, `AreKnownCalls` and `IsKnownCallOnANumber`, which a limit's call names must meet, read Linux's table and its `commands` | Signatures |
| `generated/src/Prelude/Allowed.antt`, line 37 | A comment: a name must be a row's in Linux's table | Signatures |
| `generated/src/Source/Claims.antt`, lines 23, 125 and 135; `Source/Main.antt`, lines 12 and 16 to 21; `Logic/Special.antt`, lines 19 and 44 | `main`'s claim is `Inputs → Claim`, of Linux's `Inputs`, and `ProvesClaim` asks it to be `claim_of main (started_with inputs)` | Input |
| `descriptions/src/Io/Inputs.antt`, lines 16 and 41 to 114; `Io/Started.antt`, lines 10 and 20 to 31 | What every thread owns of Linux's three input statics, and the model `main` reads: argv and the environment as strings of bytes from 1 to 255 | Input |
| `descriptions/src/Crate.antt`, lines 21 and 230 to 238 | `in_every_program` lists Linux's input static, `input_bounds_id`, beside the built-in types | Input |
| `descriptions/src/Linking/Marking.antt`, lines 12 and 55 | The marking rule of that static | Input |
| `statements/src/Io/Inputs.antt`, lines 20 and 60 to 148; `Io/Started.antt`, line 10; `Linking/Agreeing.antt`, lines 22 and 165 to 168 | The proofs about Linux's input statics, and the link's agreement that a program defines them as listed | Input |
| `glue/src/Logic.antt`, line 109; `glue/src/Proofs/Claims.antt`, lines 13 and 23 | `Inputs` re-exported for crates' files, and a claim over it | Input |
| `generated/src/Linking.antt`, line 113; `Source/Types.antt`, line 91; `Logic/Constants.antt`, lines 27, 30 and 52; `Statics/Cells.antt`, line 183; `descriptions/src/DataType.antt`, line 146 | `x86_64` as the target of declarations that, by their comments, nothing reads but values or the word's width | Stand-in |
| `sep/src/Statements/Scalars.antt`, line 28; `sep/src/Places/Variants.antt`, line 66; `typing/src/Rules/Vectors/Lanes.antt`, lines 242 to 247; `semantics/language/src/Proofs/Usable/Layouts.antt`, lines 41, 46 and 214 | `x86_64` for a fact that holds of every target of its pointer size, or as the bound "no target has larger types than x86-64" | Stand-in |
| `swapping/src/Row.antt`, lines 70 to 77; `Stub.antt`, `Places.antt`, `Flatness.antt`, `Arguments.antt`, `Scalars.antt` | A routine written in x86 imports fact `0x8664`, `host.target ≡ x86_64`; `routines/src/Tree.antt`, line 114, reads x86's registers | Tied to x86 |

A stand-in needs no patch: `scalar_with` reads only `unsigned_word` and `signed_word` of its target
(`descriptions/src/Linking/Constant.antt`, lines 50 to 55), which depend on the pointer size alone, 64 bits for
`solana` and `x86_64`; a lemma that the two give one value, by `refl`, would show it (T0 until written). A crate that
uses a routine tied to x86 asks fact `0x8664`, which no host on `solana` gives, so it fails to link, as it should.

Commands, in `rattle/logic`:

```sh
grep -rn -E 'RattleLinux|RattleCallTable|x86_64|is_for_x86|on_x86|linux_' --include='*.antt' \
  generated/src descriptions/src statements/src glue/src sep/src typing/src swapping/src routines/src \
  semantics/language/src
grep -l '"RattleGenerated"' $(find .. -name antt-project.json)
```

The second lists the projects that mount the generated logic: `checker`, `generated/tests`, `glue`, `statements`,
`statements/tests`, `typing`, `compiler/lemmas` and `reference/mounts/syntax`.

## 2. What the compiler emits for a crate, and what its front end assumes

| Where, in `compiler/` | What it cites or fixes |
|---|---|
| `proving/goals/src/system_calls.rt`, line 27 | `system_call_uses NAME` for each call a function declares |
| `proving/descriptions/src/claims.rt`, line 641 | `ProvesClaim`, for `main` |
| `proving/statements/src/entry.rt`, lines 83 and 132 | `started_with` and `Inputs`, for `main`'s entry |
| `proving/prover/src/target.rt`, lines 36 and 37; `verdict/staged.rt`, line 188 | `targeting x86_64`, the instance for what is checked for just the build's target: statics' first values and MIR's types (`proving/statements/README.md`, A `usize`'s width); `TypedCrate x86_64 limits` (`layouts.rt`, line 221) |
| `proving/prover/src/verdict.rt`, lines 295 and 369 to 372; `verdict/staged.rt`, lines 107, 144, 152, 206 to 234 and 482 to 483; `verdict/assuming.rt`, lines 334 and 395 to 396 | The verdict, `IsVerified x86_64 limits linux_calls linux_loader`, proved through `RattleLinuxHost` |
| `proving/proof-terms/src/terms/text.rt`, line 30 | A message naming `#![targets("x86_64-linux")]` |
| `resolve/src/collect/options.rt`, lines 52, 165 to 183, 422 and 429; `driver/src/outputs.rt`, line 44 | `BuildTarget::X64Linux`, the one target, its name and its encoding |
| `syntax/expand/src/conditions.rt`, lines 137 and 143 to 157 | The values a `#[cfg]` sees (section 6) |

The compiler cites the first three rows by name, so a patch that keeps those names and changes what they mean needs
no change to the compiler there. The verdict is not used (section 5).

Each step of the compiler compares the libraries it is given with the list of hashes it was built with, and refuses
one that differs, `NotAsBuilt` (`compiler/proving/known-logic/src/lib.rt`, lines 6 to 9 and 52 to 76; the list is
`compiler/proving/logic-hashes`, from `bazel/BUILD.bazel`, lines 88 to 93). The list holds `linux/inputs`,
`linux/table`, `linux/calls`, `linux/signatures`, `descriptions`, `generated`, `statements` and `glue` (lines 35 to
86). So every option needs a compiler built from the changed bytes. Rattle's README gives the cost: a first bootstrap
of four to six hours with 32 GiB on x86-64 Linux, then `./bootstrap.sh build/rattle` in about 45 minutes after an
edit to the compiler or the logic (`README.md`, lines 31 and 55 to 62). The executable is built without checking its
own proofs (line 21). Not run here: this machine is ARM.

## 3. How AnTT and Bazel find a library

From `antt/docs/packaging.md`, section 2.2, and its line 378:

- What a `use` line may name is decided by the importing library's own project file alone. So the generated logic
  reaches its signatures through its own relative mount, whatever our project mounts.
- A library is its folder, as the file system resolves it, and two folders that give one name are refused. So every
  library in one check comes from one tree.
- Library graphs are acyclic: a project file with a cycle is refused when it is read.

Bazel lays each project out by its relative mounts, "which hold there whichever repository each came from"
(`bazel/lay_out.sh`, lines 5 and 6), so a mount in Rattle's tree is relative, never absolute. The second rule makes one
copy serve every project: `compiler/lemmas` mounts `RattleGenerated` (`antt-project.json`), and `bootstrap/backend`
and the x86 model's projects mount `compiler/lemmas`, so ADR-0008's imports and a program's crates see the generated
logic in one folder, or they cannot meet in one check.

## 4. The options, counted

(a) `run-antt` mounts the pinned checkout read only at `/rattle`; a second bind mount over
`/rattle/rattle/logic/linux/signatures` is the one way to give AnTT Solana's module under that name. `check-rattle`
and `tree-hash` read the host's checkout, `check-layers` our project files, `check-trusted` our tracked files and
`TRUSTED.md`; none reads the container's mounts. It cannot carry the input: `descriptions/src/Io/Inputs.antt` reads
`inputs.arguments` and `inputs.environment` as strings, each byte from 1 to 255 (lines 41 to 106), and Solana's input
holds zeros. Nor the target: `x86_64` is a definition in `semantics/language/src/Target.antt`.

(b) The patches:

| Patch | What | Lines | Basis |
|---|---|---|---|
| Signatures | Section 7: 8 files, 2 of them new | 31 added, 7 removed | measured: `git apply --stat` |
| Input | The 12 files of section 1 that import Linux's `Inputs`, re-pointed; the ownership and model of the input rewritten; `in_every_program` and the marking rule; Solana's input as a leaf library in the copy, as the signatures are | about 350, T0 | Linux's four files of input proofs and model, 114, 31, 148 and 25 lines (`wc -l`), plus about 30 re-pointed. A weak basis: ADR-0011's input is several statics, some writable, behind a layout, and Linux's is three read-only statics |
| Target | `conditions.rt`, 5 lines (section 6); `BuildTarget` gains a Solana variant, about 8 lines in `options.rt` and 1 in `outputs.rt`; `target.rt` and `verdict/staged.rt` cite Solana's target, 2 lines; `text.rt`, 1; Solana's target as a leaf library in the copy, about 25 lines of project and BUILD files and 1 of `stated_logic` | about 45, T0 | the rows of section 2. Changing compiler code may break the compiler's own proofs of `resolve`, `expand` and `prover`, which this does not count |

(c) The four libraries that name Linux's signatures or input, `generated`, `descriptions`, `statements` and `glue`,
hold 258 files and 34,768 lines of source. A fork must also take each Rattle library that mounts one of them, at any
remove, since its project file names them by relative path: 9 libraries with 591 files and 131,768 lines, beside
their tests, and `bootstrap/backend`, `bootstrap/proof`, `compiler/lemmas` and the x86 model's projects.
`logic/linux/host`, 10 files and 2,551 lines, is left out: it proves Linux's host, which a Solana fork drops. Counted
with this, in `rattle/`:

```sh
python3 -I - <<'EOF'
import json, os, glob
projects = {}
for p in glob.glob('**/antt-project.json', recursive=True):
    d = os.path.dirname(p)
    projects[d] = {os.path.normpath(os.path.join(d, v)) for v in json.load(open(p)).get('mounts', {}).values()}
reach = {'logic/generated', 'logic/descriptions', 'logic/statements', 'logic/glue'}
while more := {d for d, m in projects.items() if m & reach and d not in reach}:
    reach |= more
own = [d for d in reach if d.startswith('logic/') and '/tests' not in d and not d.startswith('logic/linux/')]
files = [f for d in own for f in glob.glob(d + '/src/**/*.antt', recursive=True)]
print(sorted(reach), len(own), len(files), sum(sum(1 for _ in open(f)) for f in files))
EOF
```

It prints the 29 projects that reach the four, and `9 591 131768`. The four alone: `find generated/src
descriptions/src statements/src glue/src -name '*.antt' | xargs cat | wc -l` in `rattle/logic` gives 34,768.

## 5. Signatures, rows, host facts, and the verdict

Linux keeps three parts apart: the rows, `logic/linux/calls`, with its table from `build/call-table`; what a crate
assumes, `logic/linux/signatures`, which `logic/generated/BUILD.bazel` lists as trusted (line 39); and the proofs that
each signature fits its row, `logic/linux/host/src/Proofs.antt`, whose `call_fact` (lines 738 to 743) makes each one a
host fact numbered `fact_for_call name` (`descriptions/src/Linking/HostFacts.antt`, lines 54 to 68). Solana's follow:

- **Signatures**, trusted: `rattle/logic/solana/signatures` in the copy, from `spec/solana/signatures/src`, one for
  each row of ADR-0005 as ADR-0011 amends it: `invoke`, `finish`, `log`, `set_return_data`, `get_return_data`, `report`,
  and `exit` when its row exists. A signature's predicates, such as ADR-0005's `accepts_invoke` and `passes_invoke`,
  live with it. It exports `signature_of`, `look_up` and `commands`, empty, as the generated logic imports them. It may
  mount nothing that mounts `RattleGenerated`, as `RattleStatements` does, or the graph has a cycle.
- **Rows**, trusted, in `spec/solana`, the table `IsVerified` takes.
- **Fits**, checked, in `theory/`: `HasSystemCall name signature`, which is
  `HasCallAs (is_report name) host.target host.system_calls name signature` (`HostFacts.antt`, line 57): `true` for
  `report`, `false` for every other name. RQ-PLAT-017; `logic/specs/src/SystemCalls.antt`, lines 625 to 642.

Every project of ours mounts the signatures at `/rattle/rattle/logic/solana/signatures`, the folder the generated
logic reaches, and never at `spec/solana/signatures`: two folders of one library are refused.

**The verdict.** `IsVerified` has three fields (`guarantees/src/Verified.antt`, lines 50 to 58): `typed`,
`ProgramIsTyped target limits loader.exports crates`; `loads`, `LoadsAlone` of the linked program; and `correct`,
`IsCorrectForAllInputs`, a proof for every input the loader may give. `closed_under`
(`statements/src/Linking/Closing.antt`, lines 347 to 375) gives the guarantee of one launch. The whole is Rattle's
staged checks: `staged_is_correct` (`statements/src/Linking/Staged/Program.antt`, line 143) for `correct`, as
`statements/tests/src/InStages.antt`, lines 87 to 108, uses it; `typed` by `refl` over the staged typing checks the
compiler emits (`compiler/proving/prover/src/layouts.rt`, `crate_is_typed`, from line 221), run for `solana`; `loads`
from the known loader's `loads`. What is Solana's own is the known host and its loader, whose Linux counterpart is
`linux/host/src/Loading.antt` and `Statics.antt`, 415 and 458 lines for three read-only statics. Not written; T0.

## 6. What a crate's theorem takes from the loader, and what the front end assumes

Under ADR-0011 the loader's one export is the read-only layout, and every other static of the input is reached through
its pointers. A crate's theorem takes:

1. The input's type and the model of it that `main`'s clauses read: a `Launcher`'s `Input` and `model`
   (`statements/src/Program.antt`, lines 15 to 18). Linux's model is argv and the environment
   (`descriptions/src/Io/Started.antt`, lines 20 to 21); `main`'s claim is a function of it (section 1).
2. The layout's static id and type, which code may name (`guarantees/src/Typed.antt`, lines 148 to 161).
3. What every thread owns of it: a `Definition` listed in `in_every_program`, since a loader's uses must be listed in
   every `Listing` (`statements/src/Linking/Launching.antt`, line 114), and a `Listing` is sure of no others
   (`descriptions/src/Crate.antt`, lines 241 to 245); and its marking rule (`Linking/Marking.antt`, line 55).

`may_give`, the statics and their placement are `IsVerified`'s and the loader's, not a crate's.

The front end answers `#[cfg]` from fixed values (`compiler/syntax/expand/src/conditions.rt`). Solana's Rust gives:

| Condition | Rattle | Solana | Source in `rust:` |
|---|---|---|---|
| `unix` (line 137) | set | not set | `compiler/rustc_session/src/config/cfg.rs`, lines 247 to 252: set only for the family `unix` |
| `target_family` (150) | `unix` | `solana` | `compiler/rustc_target/src/spec/base/sbf_base.rs`, line 103 |
| `target_arch` (148) | `x86_64` | `sbf` | `sbf_base.rs`, line 129; `spec/mod.rs`, line 1901 |
| `target_os` (152) | `linux` | `solana` | `sbf_base.rs`, line 111; `spec/mod.rs`, line 2006 |
| `target_vendor` (154) | `unknown` | `solana` | `sbf_base.rs`, line 117 |
| `target_env`, `target_abi` (147) | empty | empty | `sbf_base.rs`, line 101 |
| `target_endian` (149) | `little` | `little` | `sbf_base.rs`, line 100 |
| `target_pointer_width` (153) | `64` | `64` | `sbf_base.rs`, line 128 |
| `panic` (146) | `abort` | `abort` | `sbf_base.rs`, line 112 |
| `target_has_atomic` (151) | 8 to 64, `ptr` | 8 to 64, `ptr` | `sbf_base.rs`, line 108, `max_atomic_width` 64; `spec/mod.rs`, lines 2814 and 2889 to 2891, `atomic_cas` true and a least width of 8; `cfg.rs`, lines 256 to 292 |

`cfg.rs` was fetched from `raw.githubusercontent.com` at the commit above; the rest is the copy read for ADR-0009. So
five lines change, and the atomics stay: Solana's Rust promises every atomic up to 64 bits, compare-and-swap included,
on one thread (`sbf_base.rs`, line 116, `singlethread`). Code under `#[cfg(target_has_atomic = "64")]` then reaches
MIR with read-modify-write steps, which our backend refuses (ADR-0004) until a statement for one thread allows them. A
program that uses one is refused by our build, not compiled otherwise than Solana's Rust would.

## 7. The copy, and how it is verified

The patch, in `toolchain/patches/0001-generated-logic-reads-solana-signatures.patch`, as `git apply --stat` gives it:

```
 rattle/bazel/BUILD.bazel                          |    1 +
 rattle/logic/generated/BUILD.bazel                |    4 ++--
 rattle/logic/generated/antt-project.json          |    2 +-
 rattle/logic/generated/src/Linking.antt           |    2 +-
 rattle/logic/generated/src/Prelude/Allowed.antt   |    2 +-
 rattle/logic/generated/src/Prelude/CallNames.antt |    3 +--
 rattle/logic/solana/signatures/BUILD.bazel        |   13 +++++++++++++
 rattle/logic/solana/signatures/antt-project.json  |   11 +++++++++++
 8 files changed, 31 insertions(+), 7 deletions(-)
```

The generated logic mounts `"RattleSolanaSignatures": "../solana/signatures"` in place of Linux's and imports
`signature_of`, `look_up` and `commands` from it. `stated_logic` lists `//logic/solana/signatures` next after
`//logic/linux/signatures`, before the generated logic, since a library sees those before it
(`known-logic/src/lib.rt`, line 9); Linux's stays, as `glue/`, `statements/tests` and `linux/host/tests` mount it.
`logic/generated/BUILD.bazel` depends on the new library (line 14) and names it trusted in Linux's place (line 39). No
Bazel was run: the BUILD edits are read, not built (T0).

The command, in order, after `check-rattle` has verified the checkout:

1. `git archive` the commit `toolchain/rattle.rev` names into a new folder outside every repository.
2. For each `toolchain/patches/NNNN-*.patch`, `git apply --check`, then `git apply`.
3. Copy each leaf library of `spec/solana` that a patch makes a place for, `src/` alone; refuse if the place is missing.
4. Run `bootstrap/mounts/generate.sh` in the toolchain's base image, with no network.
5. Write the manifest beside the copy: `commit`, a `patch SHA-256 NAME` line for each patch, a `signatures TREE-HASH`
   line for each copied folder, and `after-generate TREE-HASH` of the whole copy.

`run-antt`, given the copy, recomputes the first lines from the inputs as they are now and the last from the copy,
refuses any difference, and mounts the copy at `/rattle`. A verdict of record also needs every input committed, so
that the manifest names files that git has. Proposed: RQ-VER, "`toolchain/run-antt` shall refuse a copy of Rattle unless
its manifest names the commit that `toolchain/rattle.rev` pins, the SHA-256 of each patch in `toolchain/patches/`, the
tree hash of each folder of `spec/solana` copied into it, as they are when it runs, and the copy's own tree hash." Its
test: one copy refused for each line changed. A later ticket: `check-trusted` to read `toolchain/patches/`, as each
patch changes Rattle's trusted base.

## 8. Axioms, and the licence

AnTT's separation-logic port lists `Prim.Axiom.ac` and `Prim.Axiom.lem` (`antt/port/seplogic/antt-project.json`,
line 4), and Rattle's logic mounts it as `seplogic`; Rattle says its logic, library and compiler opt into neither
(`rattle/docs/THREAT_MODEL.md`, line 49), and its Bazel rule allows those two without a list (`bazel/antt.bzl`,
line 94). So a cache of Rattle's logic holds items that rest on them, and `antt-core` stops on that cache unless
`--allow-axioms Prim.Axiom.ac,Prim.Axiom.lem` names them. Decided: every claim of ours is judged by its own line
`axioms: …`, which must say `none`, so the standard's section 8 stands; the flag is passed only so that `antt-core`
can read a cache, never as acceptance. The row proposed for `TRUSTED.md`:

| What | Version | In use | Why it is believed | What it does not cover |
|---|---|---|---|---|
| Nothing: AnTT's axioms of choice and excluded middle, `Prim.Axiom.ac` and `Prim.Axiom.lem`, are not believed | AnTT as it ships in Rattle at the pinned commit | In use only as a flag: `antt-core --allow-axioms` names them so that it can read a cache of Rattle's logic, whose seplogic port lists them (`antt/port/seplogic/antt-project.json`) | A claim of ours stands only if `antt-core --show` prints `axioms: none` for it, and none of ours is accepted on either | Items of the cache that no claim of ours rests on; an exit status of 0, which says only that the cache was read |

Licence: each patch carries a header that says what we changed and why, which meets Apache-2.0, section 4(b), for
the files it changes; a `NOTICE` file in this repository carries Rattle's (`NOTICE` at the pinned commit's root),
for section 4(d). It is added with the first patch that lands.

## 9. The experiment

Two crate theorems, checked on the copy that section 7's command makes, with `exit` as the one call. Files, in a
scratch folder `$S` outside every repository, none committed:

| File | What |
|---|---|
| `patches-v2/0001-generated-logic-reads-solana-signatures.patch` | Section 7's patch |
| `mirror/spec/solana/signatures/src/` | The source copied in: `report` with Linux's shape, `exit` as `stops_program`, `log` as ADR-0005's `sends_one`; `commands` empty |
| `exp2/link/src/Exit.antt` | Rattle's `statements/tests/src/System/Exits.antt` with `exit` for `exit_group`: an unconfined `main` that calls `exit(1)`, whose uses are `system_call_uses "exit"`, as the compiler writes them (`goals/src/system_calls.rt`, line 27); its proof by `exit_rule`, which takes the call's host fact; `quits_is_proved`, the crate's theorem |
| `exp2/link/src/Calls.antt` | `system_call_uses "exit" ≡ [ makes_system_call "exit" stops_program, of_the_host 6 SupportsSystemCalls ]`, `IsKnownCall "exit"`, `¬ IsKnownCall "write"`, each by evaluation |
| `exp2/link/src/Link.antt` | Rattle's `generated/tests/src/Limits/Linking.antt` cut to its `main` (`spin`'s body and proof, `Limits/Library.antt`, lines 139 and 461; `Limits/Proofs.antt`, lines 128 to 140), its crate theorem, and its link by `closed_under` on `record { target = solana; limits = usual_limits; system_calls = table }` with `no_loader`, for a table of one row (`finish` as Bare's `silent_report`) and of none; `maps_nothing`, that no host on `solana` gives fact 4, `SupportsMapping`, which the whole test crate asks |

The full Linking test's crate maps pages, so it cannot link on Solana; hence the cut. The project mounts Rattle's
libraries at `/rattle/rattle/logic/…` and `Solana` from this repository, and no signatures: the generated logic
reaches them. Each run is `heavy timeout 600`, in `run-antt`'s container with `/rattle` the tree named:

| Run | Tree | Command | Verdict | Wall | Peak anonymous memory, `memory.peak` |
|---|---|---|---|---|---|
| Copies A and B | | archive, patch, signatures, tree hash | same manifest; before `generate.sh`, `55d7a1df…` | 18.3 s, 17.8 s | |
| G1, G2 | A, B | `generate.sh` | both `after-generate 2c7bd0b7…`: two runs, one tree | 6.3 s, 6.2 s | 3 MiB; 41 MiB, 26 MiB |
| C1 | A | `antt check link/src`, into a cache | 42 declarations admitted: `Calls` 3, `Link` 32, `Exit` 7; 633 dependency modules | 2.3 s | 372 MiB, 447 MiB |
| C2 | pinned | `antt check --no-cache link/src` | `Link`'s 32 admitted; refused: the 3 of `Calls`, as `system_call_uses "exit"` is `[]`, `exit` is no known call and `write` is; `quits-proof`, "record `Prim.Unit` has no field `1`", as its uses are empty; `quits_is_proved`, which rests on it | 1.7 s | 349 MiB, 391 MiB |
| C3 | A | `antt-core --kernel proved --allow-native-ext nat,char,string --allow-axioms Prim.Axiom.ac,Prim.Axiom.lem --show SolanaLink.Exit.quits_is_proved /cache` | passed, 32,720 items; `quits_is_proved` rests on 5,095 others, 2,044 answered by native code, `axioms: none` | 1.0 s | 120 MiB, 163 MiB |
| C4 | A | `antt check --no-cache` of Rattle's own Linux test, `generated/tests/src/Limits/Linking.antt` | 22 declarations admitted | 2.8 s | 592 MiB, 649 MiB |
| R1 | pinned | the same | refused: no file `build/call-table/src/Lib.antt`, which only `generate.sh` writes | 2.6 s | 523 MiB, 590 MiB |

So the copy serves both needs: `generate.sh` runs on it and gives one tree twice, Rattle's Linux test, which the
pinned tree cannot check, checks there, and a crate whose `main` makes a Solana call is proved there and refused on the
pinned tree for its signatures. Earlier runs on a copy laid out with an absolute mount gave the same verdicts for
`Link.antt`; they are superseded and not counted here.

## 10. What this does not show

- No link of the `exit` crate: it needs a row for `exit` and its `HasCallAs` proof, RQ-PLAT-017's work. The linked
  crate makes no call, so its table's one row is never read.
- No input: `no_loader` gives none, and neither `main` reads one. The input's patch is estimated, not written.
- No Rattle compiler built from the copy, and no Bazel run: section 2's costs are Rattle's README's, T0 here.
- `usual_limits` are Rattle's test limits, not Solana's, which `spec/solana` does not state yet.
- Two runs of `generate.sh` on one machine at one time; a second machine may differ.
