# Program package

Status: Frozen. This document is seam S6, and changes only by an ADR.

A program package is one example program on Solana with everything its guarantee is made of: the program, the claim
it is held to, the proof, a witness and broken twins. `programs/<name>/` holds one. This document fixes a package's
folders, the AnTT projects in it and what each may mount, the names that a package declares, which readers and tools
rely on, how `toolchain/check-cases` checks it, and what the checks of `tools/` read in it. It says nothing of any
one program's claim or proof.

A package's program is Rattle source, `.rt` files in `src/`, which Rattle's compiler rebuilt from the patched copy
of Rattle (ADR-0012) lowers to MIR (ADR-0019). Until that compiler is built, or for a construct its front end lacks,
the program is MIR written by hand in AnTT, as Rattle's own tests write programs
(`rattle/logic/statements/tests/src/System/Exits.antt`), and the package's `README.md` says why. The folders below
are fixed for that MIR form; the `.rt` form's own layout comes with the compiler (Known limits).

## The folders

A package's folders are `src/ specs/ proofs/ tests/`: the program, its claim, its proof, and its witness in
`tests/src/` beside its broken twins in `tests/broken/` (ADR-0015). That is how `spec/solana` keeps its facts and
twins, and the only place where `toolchain/check-cases` checks a project's tests and `tools/check-trace` takes a
`Verifies` line in AnTT.

```
programs/<name>/
  README.md
  antt-project.json         the program's project
  src/                      the program
  specs/
    antt-project.json
    src/                    the claim
  proofs/
    antt-project.json
    src/                    the guarantee and its lemmas
  tests/
    antt-project.json
    src/                    the witness, and facts
    broken/<edit>/          a broken twin beside its harmless twin
      reason
      refused/
        antt-project.json
        src/Lib.antt
      twin/
        antt-project.json
        src/Lib.antt
```

`<name>` is the program's name: lowercase letters and digits, its words joined by `-`. `<Name>` is the same words,
each begun with a capital, joined with nothing: `counter` gives `Counter`, and `token-swap` gives `TokenSwap`. A
package holds these files, more modules in each `src/`, and nothing else; one that needs another file changes this
document.

| Folder | AnTT library | Holds | Imported by |
|---|---|---|---|
| `src/` | `<Name>` | The program: its functions as MIR, its crates and `main` | `proofs/`, `tests/`, the twins |
| `specs/src/` | `<Name>Specs` | The claim, and the definitions it uses | `proofs/`, `tests/`, the twins |
| `proofs/src/` | `<Name>Proofs` | The guarantee, what seam S3 asks of the claim, and the lemmas they use | `tests/`, the twins |
| `tests/src/` | `<Name>Tests` | The witness, and facts about the program or its claim | Nothing: `toolchain/check-cases` checks it |
| `tests/broken/<edit>/refused/src/` and `…/twin/src/` | `<Name>Twin` | One edit of the program, and the guarantee stated of it | Nothing: `toolchain/check-cases` checks each |

`src/` and `specs/` import nothing of the package, `proofs/` imports both, and `tests/` and the twins import all three.
`toolchain/check-cases` checks them all, `specs/` and `proofs/` as far as the witness reaches them (How a package is
checked).

## The program, in `src/`

`src/Lib.antt` is the root of `<Name>`. It declares:

| Name | Type | What it is |
|---|---|---|
| `crates` | `List CrateCode` | Every crate of the program, as `IsVerified` takes them (Rattle's `CrateCode`, `rattle/logic/guarantees/src/Crates.antt`, lines 19 to 24) |
| `main` | `FunctionId` | The id of `main` among their functions, clear of Rattle's built-in ids, which its link refuses (`rattle/logic/statements/src/Linking/Staged.antt`, lines 73 to 83): 31, as `rattle/logic/statements/tests/src/System/Exits.antt` uses, will do |

Each function is MIR, written with `RattleLanguage.Syntax` and the builder `fn` of `RattleMachineTests.Build`
(`rattle/logic/semantics/machine/tests/src/Build.antt`, line 70), as Rattle's MIR tests write one. Each is
`abbrev pub`, so that a proof can see inside it, with one doc line in prose that says what it does, never the Rattle
source it stands for, which `tools/check-comments` refuses as commented-out code (ADR-0017). A large program puts its
functions in modules of their own below the root. `src/` holds no proof and no `Verifies` line, and mounts nothing of
the package; it may mount `spec/solana` for a value of Solana's that the program reads, such as where a word lies in
the loader's layout, so that the value is written once.

## The claim, in `specs/`

`specs/src/Lib.antt` is the root of `<Name>Specs`. It declares `claim : Input → Claim {κ, μ}`: for each input that the
loader may give, what every run of the program must meet. `Input` is `spec/solana`'s (`src/Input.antt`), and `Claim`
is Rattle's (`rattle/logic/guarantees/src/Guarantee.antt`, lines 39 to 49). `claim` is `abbrev pub`, and one plain
sentence above it says the same thing, as the standard asks of every statement (section 8). The definitions that it
uses stand in `specs/` too, each with its sentence.

`specs/` mounts no library of the package, so a claim is written from the input and the events alone, never from the
program it judges. It holds no proof and no `Verifies` line. What a reader must believe of a package is in `specs/`
and in the statement of `guarantee`, below: both are read, not proved.

## The guarantee, in `proofs/`

`proofs/src/Lib.antt` is the root of `<Name>Proofs`. It declares:

| Name | Type | What it says |
|---|---|---|
| `guarantee` | `IsVerified solana solana_limits solana_calls solana_loader crates main claim` | On Solana, the program is well typed, its own statics load, and on every input that the loader may give, its runs meet `claim` (`rattle/logic/guarantees/src/Verified.antt`, lines 50 to 58) |
| `ends_by_finish` | `(input : Input) → EndsByFinish (claim input)` | The claim implies what seam S3 asks of every claim on Solana: nothing is asked after a `finish` event, a run that succeeds ends with one, and a run that fails has none |

Each has one plain sentence and a `Verifies` line above it. `solana`, `solana_limits`, `solana_calls` and
`solana_loader` are the target, limits, system-call table and loader of `spec/solana`, taken as they are: a package
never states its guarantee of another target, other limits, another table or a loader whose `may_give` is narrowed.
`guarantee` itself names one input that the loader may give and on which `main` starts (its `correct.starts`).

The lemmas lie in other modules of `proofs/src/`, each named for what it states, with its sentence. A lemma that a
second package needs moves to `theory/` (the standard, section 3). So that a twin can state the guarantee of its edit
by the package's own proof, `proofs/` may also export the guarantee as a function of the part that the twins edit.

## The witness and the twins, in `tests/`

`tests/src/Lib.antt` is the root of `<Name>Tests`, and declares `pub mod Witness` and a module for each group of
facts.

### The witness

`tests/src/Witness.antt` declares these, in this order. In the table, `program` stands for the linked program,
`link solana solana_limits solana_calls crates`.

| Name | Type | What it says |
|---|---|---|
| `input` | `Input` | One input, written out in full |
| `allowed` | `solana_loader.may_give input ≡ true` | The loader may give it |
| `outcome` | `Outcome` | How the run below ends |
| `events` | `List Event` | The events of the run below |
| `ends` | `MayEnd (loaded solana_loader program main input) (main_call main) outcome events` | Some run of `main` on `input` ends so, with these events (`rattle/logic/semantics/machine/src/Machine.antt`, line 187) |
| `concludes` | `∥ MayEndAs (claim input) outcome events ∥₁` | That run meets the claim, by `guarantee` (`Guarantee.antt`, lines 59 to 71 and 123 to 125) |

`allowed` and `ends` meet every assumption of `guarantee` for `input` (`StartsWith`, `Verified.antt`, lines 37 to 40),
and `concludes` reaches its conclusion, so the guarantee is shown not to hold only for want of a run (HZ-3). Where
the claim says anything of a run that succeeds, the witness's run succeeds: `outcome` is `returned` of 0 as a `u8`.
The `Verifies` line of the witness stands above `concludes`.

`concludes` is how `toolchain/check-cases` reaches `proofs/` and `specs/`: a module of either that nothing reaches
from it is not checked, and is a finding. Other modules of `tests/src/` hold facts about the program or the claim,
each with a sentence, such as a negative fact that the claim refuses a run it must refuse.

### The broken twins

Each case is a folder `tests/broken/<edit>/`, where `<edit>` names the fault in words joined by `-`, such as
`adds-two`. It holds:

- `reason`: words that AnTT prints when it refuses `refused/`, enough to name the declaration and the goal at which the
  fault shows;
- `refused/`: the project `<Name>Twin`, whose `src/Lib.antt` edits one thing of the program and states, of the program
  so edited, the guarantee with the type that `guarantee` has, by the package's proof. AnTT must refuse it, with exit
  status 1 and the words in `reason`; status 3, a limit, is no refusal;
- `twin/`: the same file with a harmless edit at the same place, which AnTT must accept.

The two files differ only at the edit: the same statement and the same proof. A twin never edits the claim, the
statement, `spec/solana` or `theory/`. Each clause of the claim has at least one case whose edit breaks that clause
alone, and is refused for it. Each file begins with one comment line that says what it edits and whether AnTT must
refuse or accept it. Twins carry no `Verifies` line: `toolchain/check-cases` prints their verdicts.

## Projects and mounts

Each project file holds `name`, `mounts` and `native-extensions`, and nothing else, as `spec/solana`'s do. With no
`src` key its modules lie in `src/` beside it, and with no `axioms` key it accepts no axiom. `native-extensions` is
`["nat", "char", "string"]`, which Rattle's logic is written on: a check enables only what the project file it starts
from names (Rattle's `antt/docs/packaging.md`, line 347).

Every project of a package may mount Rattle's logic, which the row of `programs/` names (ADR-0015): a package writes
MIR in Rattle's syntax and states Rattle's `IsVerified`, and a module's imports begin only at its own library and at
those that its project file mounts (`packaging.md`, lines 337 to 339). A library is mounted under its own name. Paths
in this repository are relative, and Rattle's lie below `/rattle/`, where `toolchain/run-antt` mounts the pinned
checkout or the patched copy: `std` at `/rattle/antt/lib`, `native` at `/rattle/antt/lib/native`, and Rattle's
libraries below `/rattle/rattle/logic/` under the names their own project files give them.

| Project file | Library | May mount |
|---|---|---|
| `antt-project.json` | `<Name>` | Rattle logic; `spec/solana` |
| `specs/antt-project.json` | `<Name>Specs` | Rattle logic; `spec/solana` |
| `proofs/antt-project.json` | `<Name>Proofs` | `<Name>` at `..`; `<Name>Specs` at `../specs`; Rattle logic; `spec/solana`; `theory/` |
| `tests/antt-project.json` | `<Name>Tests` | What `proofs/` may, and `<Name>Proofs` at `../proofs` |
| `tests/broken/<edit>/refused/antt-project.json` and `…/twin/antt-project.json` | `<Name>Twin` | What `tests/` may, each path three folders further up: `../../../..` in place of `..` |

From the package's root, `spec/solana` is `../../spec/solana` and a part of `theory/` is `../../theory/<part>`. From
`specs/`, `proofs/` and `tests/` each path has one `../` more, and from a twin's `refused/` or `twin/` three more than
from `tests/`. A package mounts no other package, and nothing that the row of `programs/` does not name. AnTT reads
each mounted library by its own project file, refuses a cycle of mounts, and refuses two folders that give one name
(`packaging.md`, lines 337 to 349 and 378), so no library of a package is named as one of `spec/solana`, `theory/` or
Rattle.

A library that reaches Solana's system-call signatures, through `theory/fits` or Rattle's generated logic,
checks only on the patched copy, where `/rattle/rattle/logic/solana/signatures` exists (`toolchain/README.md`, The
patched copy). A package whose program makes a system call is checked there.

## How a package is checked

From the repository's root, with `RATTLE_DIR` and `TOOLCHAIN_OUT` set as for `toolchain/run-antt`:

```sh
RATTLE_COPY=<copy> toolchain/check-cases programs/<name>
```

`check-cases` verifies the checkout once and runs `antt check --no-cache`, through `run-antt`, from the package's
folder (`toolchain/README.md`, Cases):

1. on `src`: the program's whole library, "the project is accepted";
2. on `tests/src`: the tests' whole library, and what it reaches of the others, which through `concludes` is the
   guarantee, its lemmas, the claim and the program, "its tests are accepted" (Rattle's `antt/docs/tooling.md`,
   line 219);
3. for each case below `tests/broken/`, on `<case>/refused/src`, which must exit with 1 and print the words in its
   `reason`, and on `<case>/twin/src`, which must pass.

It prints `ok` or `FAIL` for each, and how many cases it found, and fails if one fails. A guarantee stands only on
a run in which every line is `ok`. Each check elaborates again all that it reaches, with no cache, so the run's time
grows with the number of twins.

A verdict that is published is also rechecked by AnTT's slow kernel, which prints the guarantee's statement and the
axioms it rests on (`docs/COMMANDS.md`; `toolchain/README.md`, Commands). The first command fills a cache, and the
second rechecks it; the guarantee stands only if it rests on no axiom.

```sh
RATTLE_COPY=<copy> ANTT_CACHE_DIR=<folder> toolchain/run-antt programs/<name>/tests antt check src
RATTLE_COPY=<copy> ANTT_CACHE_DIR=<folder> toolchain/run-antt programs/<name>/tests \
  antt-core --kernel proved --allow-native-ext nat,char,string --show <Name>Proofs.guarantee /cache
```

## What the checks of `tools/` read

| Check | What it reads in a package |
|---|---|
| `check-layers` | Every tracked file must lie in a folder that a row covers, which `programs/`'s does, and every `.antt` file below a project file. Each project file's mounts are judged against the row of `programs/`: a relative path must stay in the repository and point into a folder that the row names, and a path below `/rattle/` must lie in a part of Rattle that the row names. A `.rt` or Bazel file is refused, since it cannot read their imports yet |
| `check-proofs` | Each project file's `native-extensions`, each of which must have its line in `tools/allowed-native-extensions.txt`, three for each project file, and its `axioms`, which none has; and each `.antt` file's axioms and holes, which `tools/allowed-axioms.txt` allows in no package |
| `check-trace` | A `Verifies` line in AnTT counts only directly above a definition in a `tests/` or `proofs/` folder: above `guarantee`, `ends_by_finish` and lemmas in `proofs/src/`, and above `concludes` and facts in `tests/src/`. One in `src/` or `specs/` is refused. Each requirement it names must exist |
| `check-trusted` | Nothing: it reads the files of `spec/` and the rows of `docs/assurance/TRUSTED.md`. A package's claim and the statement of its guarantee are what a reader must believe they say, so a row of `TRUSTED.md` names each package's `specs/`, kept by hand |
| `check-comments`, `check-private` | Every file, as anywhere: no requirement ID in a comment outside `tests/` and `proofs/`, and no private word |

## The README

`README.md` says, in this order: what the program does; its claim in plain words, with its tier, T2 once
`check-cases` passes on it; the command that checks it; a table of its broken twins, each case with its fault and the
goal at which AnTT refuses it; and what the guarantee does not say. That last part names every assumption of the
claim, and ADR-0014's exception, which every guarantee on Solana has: the model lets a store into the data of an
account passed writable that the program does not own succeed, where Agave fails the instruction, so no guarantee
promises that a run does not fault.

## Names

- The names above are the seam's. A package may declare more, each `pub` only where another library uses it.
- `data` is AnTT's reserved word and names nothing (`antt/docs/elaborator/s2-lexing-layout-mixfix.md`, line 19).
- A module never has its library's name, such as `src/Counter.antt` in `Counter`: AnTT refuses it as unusable
  (`antt/docs/packaging.md`, line 360). Each library's root is its `src/Lib.antt`.
- Each `use` list names exactly what its module uses, since AnTT warns of a name that is brought in and not used.

## Examples

These show a made-up program, `deny`, which fails every instruction: `main` exits with status 1. Its program and its
claim are checked by AnTT as they stand here, against `spec/solana` and the pinned Rattle. Its guarantee needs a
proof through a host for Solana, Rattle's `Host` and `KnownHost` for `spec/solana`'s target, limits, table and loader,
which does not exist yet, and its witness and twin need that proof. So they are shown as a tree, two project files
and a `reason`, with what each holds in words; the first package checks their form.

```
programs/deny/
  README.md
  antt-project.json
  src/Lib.antt                  exits_with_one, crates, main
  specs/antt-project.json
  specs/src/Lib.antt            claim
  proofs/antt-project.json
  proofs/src/Lib.antt           guarantee, ends_by_finish
  tests/antt-project.json
  tests/src/Lib.antt            pub mod Witness
  tests/src/Witness.antt        input, allowed, outcome, events, ends, concludes
  tests/broken/exits-with-zero/
    reason
    refused/antt-project.json
    refused/src/Lib.antt        main exits with status 0: refused, since the claim asks for 1
    twin/antt-project.json
    twin/src/Lib.antt           main does nothing, then exits with status 1: accepted
```

`programs/deny/antt-project.json`:

```json
{
  "name": "Deny",
  "mounts": {
    "RattleGuarantees": "/rattle/rattle/logic/guarantees",
    "RattleLanguage": "/rattle/rattle/logic/semantics/language",
    "RattleMachineTests": "/rattle/rattle/logic/semantics/machine/tests",
    "std": "/rattle/antt/lib"
  },
  "native-extensions": ["nat", "char", "string"]
}
```

`programs/deny/src/Lib.antt`:

```antt
-- `deny`, a program that fails every instruction it is given.

from RattleGuarantees.Crates use CrateCode
from RattleLanguage.Syntax use
    Function, FunctionId, Intrinsic, Ty, assign, constant, intrinsic, isize, skip, u8, ◌⨾◌ as ◌⨟◌
from RattleMachineTests.Build use fn
from std.List use List, [], ◌∷◌

-- `main`: it exits with status 1, and makes no other call.
abbrev pub exits_with_one : Function
exits_with_one = fn [] (Ty.int u8) [ isize ] λ code.
    assign code (intrinsic (Intrinsic.system_call "exit") [ constant (Ty.int u8) 1 ]) ⨟ skip

abbrev pub crates : List CrateCode
crates = [
  record { types = []; impls = []; functions = [ (31, exits_with_one) ]; statics = []; thread_locals = [] } ]

abbrev pub main : FunctionId
main = 31
```

`programs/deny/specs/antt-project.json`:

```json
{
  "name": "DenySpecs",
  "mounts": {
    "RattleGuarantees": "/rattle/rattle/logic/guarantees",
    "Solana": "../../../spec/solana",
    "std": "/rattle/antt/lib"
  },
  "native-extensions": ["nat", "char", "string"]
}
```

`programs/deny/specs/src/Lib.antt`:

```antt
-- What `deny` must do on Solana, whatever input the loader gives it.

from RattleGuarantees.Calls use calls_of
from RattleGuarantees.Guarantee use Claim
from Solana.Input use Input
from std.Bool use false
from std.List use []
from std.Option use none
from std.Path use ◌≡◌

-- Every run of `deny`, whatever its input, completes no system call, and one that ends does so with status 1.
abbrev pub claim : Input → Claim {0, 0}
claim _ = record {
  always = λ events. calls_of events ≡ [];
  ensures = λ status events. (status ≡ 1) × (calls_of events ≡ []);
  may_panic = false;
  total = none;
  detaches = false;
  limit = none;
}
```

`exit` never replies, so a run that ends by it has completed no call, and makes neither an `invoke` nor a `finish`
event; its status, 1, fails the instruction (ADR-0005). `ensures` repeats `always` so that `ends_by_finish` follows
from it alone.

`proofs/src/Lib.antt` declares `guarantee` and `ends_by_finish` with the types above and the libraries' names `Deny`
and `DenySpecs`. `tests/src/Witness.antt` gives an input of one account passed writable and no instruction data,
`allowed` by evaluation, the outcome `stopped` after the one event that requests `exit` with 1, `ends` as the steps
of that run, and `concludes` from `guarantee`.

`programs/deny/tests/antt-project.json`, with the libraries that the witness names:

```json
{
  "name": "DenyTests",
  "mounts": {
    "Deny": "..",
    "DenyProofs": "../proofs",
    "DenySpecs": "../specs",
    "RattleDenotation": "/rattle/rattle/logic/semantics/denotation",
    "RattleGuarantees": "/rattle/rattle/logic/guarantees",
    "RattleIntegers": "/rattle/rattle/logic/semantics/integers",
    "RattleLanguage": "/rattle/rattle/logic/semantics/language",
    "RattleMachine": "/rattle/rattle/logic/semantics/machine",
    "Solana": "../../../spec/solana",
    "std": "/rattle/antt/lib"
  },
  "native-extensions": ["nat", "char", "string"]
}
```

`programs/deny/tests/broken/exits-with-zero/refused/antt-project.json`, with each path of the package and of
`spec/solana` three folders further up than in `tests/`, and the libraries that the edit and the statement name:

```json
{
  "name": "DenyTwin",
  "mounts": {
    "Deny": "../../../..",
    "DenyProofs": "../../../../proofs",
    "DenySpecs": "../../../../specs",
    "RattleGuarantees": "/rattle/rattle/logic/guarantees",
    "RattleLanguage": "/rattle/rattle/logic/semantics/language",
    "RattleMachineTests": "/rattle/rattle/logic/semantics/machine/tests",
    "Solana": "../../../../../../spec/solana",
    "std": "/rattle/antt/lib"
  },
  "native-extensions": ["nat", "char", "string"]
}
```

`refused/src/Lib.antt` is `src/Lib.antt` with the constant 1 given to `exit` made 0, and the guarantee stated of the
result by the package's proof; `twin/src/Lib.antt` puts `skip ⨟` before the call instead. A `reason`, made up here,
since the words are what AnTT prints for the real file:

```
TypeMismatch: in `guarantee`
```

## Known limits

- A program written as MIR by hand has a guarantee about that MIR, which reaches T2 at most. A package holds no
  ELF, trace or input for the simulator: the backend and seam S5 add them, by an ADR that changes this document.
- When a program is Rattle source, as ADR-0019 makes the rule, `src/` holds `.rt` files, Rattle's compiler rebuilt
  from the patched copy gives the MIR and a crate theorem, and `specs/` and `proofs/` take Rattle's layout for a
  crate, with their AnTT files in the folders themselves (`rattle/docs/REFERENCE.md`, A crate). `check-layers` must
  first read `.rt` and Bazel files.
- A refused twin shows that the package's proof fails for its edit, at the goal in its `reason`, not that the edited
  program breaks the claim on some input.
- `check-cases` checks of `specs/` and `proofs/` only what `concludes` reaches.
- `check-trusted` reads nothing of a package, so its row in `TRUSTED.md` is kept by hand.

## Sources

- ADR-0001, ADR-0005, ADR-0008, ADR-0012, ADR-0014, ADR-0015 and ADR-0017. `docs/ARCHITECTURE.md`, The folders and
  The dependency rule; `docs/STANDARD.md`, sections 3, 8 and 15; `toolchain/README.md`, Cases and The patched copy; seam
  S3, `docs/seams/events-and-calls.md`, for `EndsByFinish` and the call table.
- `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: `rattle/logic/guarantees/src/Verified.antt`,
  `Guarantee.antt` and `Crates.antt`; `rattle/logic/semantics/machine/src/Machine.antt`;
  `rattle/logic/semantics/machine/tests/src/Build.antt`; `rattle/logic/statements/tests/src/System/Exits.antt`, lines
  68 to 70, from which `exits_with_one` is taken; `rattle/docs/REFERENCE.md`, A crate; and in `antt/docs/`,
  `packaging.md`, `tooling.md` and `elaborator/s2-lexing-layout-mixfix.md`, at the lines named above.
