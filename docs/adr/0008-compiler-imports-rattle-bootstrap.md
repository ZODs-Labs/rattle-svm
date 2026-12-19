# ADR-0008: The compiler may import Rattle's bootstrap backend, and its proof the bootstrap proof

Status: Accepted, by the owner

## Context

ADR-0004 decides that the first backend reuses Rattle's steps from MIR to the words language, and that Rattle's
words-level proof is imported, else patched, else forked. Importing needs two imports that the layer table of
`docs/ARCHITECTURE.md` does not allow: `compiler/` would import Rattle's bootstrap backend
(`rattle/bootstrap/backend/`), and `compiler/proof/` its proof (`rattle/bootstrap/proof/`), whose project file mounts
Rattle's x86 model, Linux's platform model, the threads proof and Rattle's logic, and reaches the Linux, x86 and
runtime-theory proofs through `rattle/build/mounts/`, which `rattle/bootstrap/mounts/generate.sh` writes. Every AnTT project also mounts AnTT's
library, which no row of `compiler/`, `compiler/proof/` or `programs/` names. The table comes from the standard, so
only an ADR that the owner has accepted changes it.

## Options

### Allow both imports
Cost: the rows of `compiler/` and `compiler/proof/` grow, and the trusted base gains the mount generator and the
project files that pick those modules (ADR-0004). Keeps the order the standard asks for: import, then patch, then copy.

### Allow the backend only
Cost: the words-level proof is ours to fork or rewrite, about 12,400 lines on ADR-0004's count. Rules out importing.

### Allow neither
Cost: our own code and proof from the words down, and the backend's own steps too. Rules out reusing Rattle's backend.

## Decision

Allow both. The rows become:

- `compiler/`: `spec/`, `spec/solana/`, `spec/machine/`, Rattle MIR, Rattle bootstrap backend, Rattle AnTT library.
- `compiler/proof/`: `spec/`, `spec/solana/`, `spec/machine/`, `theory/`, `compiler/`, Rattle logic, Rattle bootstrap
  proof, Rattle AnTT library. The bootstrap proof mounts Rattle's x86 model, Linux's platform model and the threads proof;
  the Linux, x86 and runtime-theory proofs come through the generated `rattle/build/mounts/`. Each is named in
  `TRUSTED.md` when first mounted.
- `programs/`: `library/svm/`, `spec/solana/`, `theory/`, Rattle AnTT library.

The rows change in the same commit that teaches `check-layers` the two new parts of Rattle and the folders each holds,
so that the table never names a part that the check cannot read.

## What it makes harder

- The x86 model, which is about 137,000 lines, comes into the compiler's proof through the bootstrap proof's mounts.
  It is trusted where an imported lemma rests on it, and that is to be shown file by file.
- `rattle/bootstrap/mounts/generate.sh` writes into the checkout it reads, so it runs on a copy (ADR-0004).

## What would change our mind

- ADR-0004's experiment showing that the words-level proof must be forked: the imports would then be dropped.
- A part of the x86 model reaching a claim about sBPF: the import would have to be cut below that part.

## Sources

- ADR-0004, its Decision and its details file, for the counts and the mounts.
- `rattle/bootstrap/proof/antt-project.json` and `rattle/bootstrap/backend/antt-project.json` at the pinned commit.
