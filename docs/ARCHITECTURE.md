# Architecture

How the repository is laid out, which folder may use which, and where the work divides. The rules taken from the
standard, which are the layers, the dependency rule, the seams' definitions and the patterns, bind like it and change
only by an ADR that the owner has accepted. Folders are created as their work begins; the tables list them all,
present or planned.

## The shape

Ports and adapters around a pure pipeline. **Solana is a platform behind Rattle's existing port**, a target, a loader
and a table of system calls, as Linux already is (ADR-0001). Nothing Solana-specific leaks into the pipeline, and
nothing about the pipeline leaks into the model of Solana.

The path through the reference backend:

```
Rattle source -> MIR -> Rattle's MIR passes -> words -> sBPF v3 instructions -> ELF (.so)
                  |
                  proofs, checked by AnTT
```

Proofs are about MIR. Rattle's MIR passes come with a theorem that holds on any target: if the original is safe, so
is the copy, and the original allows all that the copy does (`optimizing_composes`, in
`rattle/compiler/backend/passes/optimize/README.md` at the pinned commit). Our backend starts from their output. Two
backends sit behind one interface: a reference backend in AnTT that carries the proof, and a fast backend in Rattle
that is checked against it on every build (ADR-0002).

## The folders

```
spec/            TRUSTED   AnTT. What we believe, and nothing else
  solana/                  target, loader, events, call table, the vocabulary of guarantees
  machine/                 sBPF v3: the instruction table as data, decoding, one step of execution
theory/          CHECKED   AnTT. Lemmas about spec/, witnesses, the theorem that a rule holds across transactions
compiler/
  words/                   MIR to words: Rattle's bootstrap backend, changed as little as possible
  isa/                     encode and print, read from the table in spec/machine
  select/                  words to instructions
  runtime/                 entry, abort, 128-bit math, the call to another program
  link/                    layout, long branches, ELF
  fast/                    the fast backend
  proof/         CHECKED   the reference backend's theorem
library/svm/               the Rattle crate that programs use
  src/raw/                 the only folder with `unsafe`
programs/<name>/           src/ specs/ proofs/ witness/ broken/
verify/                    Rust. Simulator, differential tests, conformance, measurement
toolchain/                 pins, numbered patches to Rattle, container recipe, build scripts
tools/                     the repository's own checks
docs/                      this file, the standard, the glossary, adr/ assurance/ reviews/ seams/
assets/                    images for the README
```

`compiler/` is provisional until ADR-0004 (open) decides how the first backend is built.

## The dependency rule

| Folder | Layer | May import |
|---|---|---|
| spec/ | specification | spec/solana/, spec/machine/, Rattle logic |
| spec/solana/ | specification | spec/, spec/machine/, Rattle logic |
| spec/machine/ | specification | spec/, spec/solana/, Rattle logic |
| theory/ | theory | spec/, spec/solana/, spec/machine/, Rattle logic |
| compiler/ | compiler | spec/, spec/solana/, spec/machine/, Rattle MIR |
| compiler/proof/ | compiler proof | spec/, spec/solana/, spec/machine/, theory/, compiler/ |
| library/svm/ | library | spec/solana/, Rattle core |
| programs/ | programs | library/svm/, spec/solana/, theory/ |
| verify/ | verification | nothing |
| toolchain/ | toolchain | Rattle AnTT library |
| tools/ | tools | nothing |
| docs/ | documents | nothing |
| assets/ | documents | nothing |

A file's layer is the row with the longest folder that contains it. A file may import a file whose layer is its own or
is named on its row, and nothing else. So a file in `compiler/words/`, whose layer is `compiler/`, may not import one in
`compiler/proof/`, which has a row of its own. Parts of Rattle are named `Rattle logic`, `Rattle MIR`, `Rattle core` and
`Rattle AnTT library`. An AnTT project file names a file of Rattle by its path below `/rattle/`, where the toolchain's
container mounts the pinned checkout, and only where its row names a part that holds the path; its other paths stay
inside the repository. `Rattle logic` holds `rattle/logic/`, `Rattle MIR` holds `rattle/logic/semantics/` and
`rattle/compiler/mir/`, `Rattle core` holds `rattle/library/core/`, and each of the three also holds AnTT's library,
`antt/lib/`, which they are written on; `Rattle AnTT library` holds that library alone. `tools/check/src/rattle.rs`
keeps this map. The standard's `spec/` is one layer, so its three rows name each other, and a row that may import
`spec/` names all three. Files at the root, such as `README.md`, need no row. A tracked file in a folder with no row is
refused, so a new folder gets its row first. `tools/check-layers` enforces this table (RQ-VER-002, RQ-VER-003,
RQ-VER-004, RQ-VER-050).

`verify/` and `tools/` import nothing of ours: a judge shares no code with what it judges (ADR-0003).

## The seams

Six interfaces let lanes work in parallel. Each is a document with examples, at `docs/seams/<name>.md`, before any
code relies on it. A seam's document path and State change with the lane that writes its document, and freezing a
seam is the Tech Lead's call. Once frozen, a seam changes only by an ADR that the owner has accepted, and every lane
that uses it is told first.

| Seam | Between | Document | State |
|---|---|---|---|
| S1 Words | `compiler/words` and `compiler/select` | `docs/seams/words.md` | not yet written; provisional until ADR-0004 (open) |
| S2 Instruction table | `compiler/isa`, `compiler/select`, `compiler/link`, `spec/machine` | `docs/seams/instruction-table.md` | not yet written; provisional until ADR-0004 (open) |
| S3 Events and call table | `spec/solana`, `library/svm`, `programs`, `verify` | `docs/seams/events-and-calls.md` | not yet written |
| S4 Runtime routine ABI | `compiler/select` and `compiler/runtime` | `docs/seams/runtime-routines.md` | not yet written; provisional until ADR-0004 (open) |
| S5 Trace format, one JSON object per line | built programs, the simulator, the reference run | `docs/seams/trace.md` | frozen |
| S6 Program package | `programs/*` and every tool that reads them | `docs/seams/program-package.md` | not yet written |

## Patterns we use, and where

| Pattern | Where |
|---|---|
| Ports and adapters | Solana behind Rattle's platform port; the simulator behind one `Runner` port |
| Pipes and filters | The compiler. Each pass is a pure function between two typed forms, with no shared state |
| Functional core, imperative shell | Every tool. Files, clocks and processes only in `main` |
| Table-driven design, one source of truth | The instruction table and the call table. Encoder, decoder, printer and docs all read them |
| Parse, don't validate | Accounts and ELF. Raw bytes become a checked type once, at the edge |
| Make illegal states unrepresentable | Account types that cannot exist without their owner, signer and size checks |
| Capability passing | Calling another program takes the whole context by `&mut`, so no stale account can survive it |
| Untrusted producer, small proved checker | Register allocation and any other clever search |
| N-version comparison | Reference backend against fast backend; our output against Rattle's x86 output |
| Strategy | The two backends behind one interface, chosen in one place |
