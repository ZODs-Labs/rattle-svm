# ADR-0019: Rattle is the language of the programs, the library and the compiler's own code

Status: Accepted, by the owner

## Context

The project exists so that a Solana program can be written in Rattle and proved (`README.md`). Yet no rule says which
parts of this repository are Rattle. The standard asks for `.rt` files "for anything with a contract" (section 4, Per
language). Seam S6 makes a program MIR written by hand in AnTT, until Rattle's compiler can be rebuilt from the patched
copy (ADR-0012). `library/svm/` and `compiler/` don't exist yet. ADR-0002 already puts the fast backend in Rattle,
beside a reference backend in AnTT. Rattle's compiler runs only on x86-64 Linux and assumes an x86-64-v3 processor
(`rattle/README.md`; `rattle/docs/THREAT_MODEL.md`, line 33, at `3237c1496bb7566637d2bacf51c67d8c984d4e56`). This
machine runs it in a `linux/amd64` container under Rosetta, which executes AVX2 and BMI2 instructions though the
container's `/proc/cpuinfo` does not list them; the bootstrap from the patched copy is under way. Rattle's language
and standard library are incomplete (`rattle/README.md`).

## Options

### Rattle wherever code runs on chain or in the compiler
Cost: Rattle builds run in the `linux/amd64` container, and our checks must learn to read `.rt` files. Proof: programs
are proved as users will write them, through Rattle's front end and the patched logic. Risk: a construct the front end
lacks. Rules out nothing that the other options keep.

### Rattle everywhere, `tools/` and `verify/` too
Cost: every check of this repository would run in the emulated container, minutes instead of seconds. Risk: `verify/`
would be built by the toolchain it judges, against ADR-0003, and Solana's runtime that it drives is Rust. Rules out a
judge that shares no code with what it judges.

### Decide the language ticket by ticket
Cost: none now. Risk: programs keep being written as MIR by hand, so the front end is never tested on Solana. Rules
out a project whose own programs are written the way its users will write theirs.

## Decision

Rattle wherever code runs on chain or in the compiler:

| Part | Language | Why |
|---|---|---|
| A program, `programs/<name>/src/` | Rattle, `.rt` | What users write, proved through Rattle's front end |
| `library/svm/` | Rattle, `unsafe` only in `src/raw/` | The crate that programs use |
| `compiler/`: its passes and the runtime routines that run on chain | Rattle, with `asm fn` where it must name sBPF instructions | Rattle's own compiler is written in Rattle; ADR-0002 puts the fast backend in Rattle |
| A contract | Rattle's `requires`, `ensures` and invariants, in the `.rt` file | The standard, section 4 |
| `spec/`, `theory/`, `compiler/proof/`, a package's `specs/` and `proofs/`, the reference backend | AnTT | Rattle's logic is AnTT; models and proofs are what it is for (ADR-0002, ADR-0004) |
| `verify/` | Rust | Solana's runtime is Rust, and the judge shares no code or compiler with what it judges (ADR-0003) |
| `tools/` | Rust | The checks run in seconds on every machine, ARM ones included, where Rattle's compiler does not run |
| `toolchain/` | POSIX shell | Glue around containers, as today |

MIR written by hand is the exception: until Rattle's compiler is built from the patched copy, or for a construct its
front end lacks, and then with the reason in the package's `README.md`. Seam S6 changes with this record: a program
is `.rt` source, and MIR by hand is that exception. The counter of RQ-PLAT-014 gains its `.rt` source once the
compiler is built.

## What it makes harder

- Every Rattle build runs in the emulated container, slower than native, and CI needs x86-64 runners or emulation.
- `check-layers`, `check-comments`, `check-private` and `check-trace` must read `.rt` files and Rattle's Bazel files.
- Each change to the patched copy rebuilds Rattle's compiler before `.rt` code checks against it.
- Where the front end lacks a construct, a program falls back to MIR by hand, and says so.

## What would change our mind

- The bootstrap from the patched copy failing (ADR-0012's own condition): programs would stay MIR by hand until it is
  fixed.
- Rattle's compiler running natively on `arm64`: `tools/` could then be weighed again.
- A Rattle build under emulation too slow to work with: the compiler would move to an x86-64 machine.

## Sources

`README.md`; `docs/STANDARD.md`, section 4; seam S6; ADR-0002, ADR-0003, ADR-0004, ADR-0012; Rattle at
`3237c1496bb7566637d2bacf51c67d8c984d4e56`: `rattle/README.md` and `rattle/docs/THREAT_MODEL.md`.
