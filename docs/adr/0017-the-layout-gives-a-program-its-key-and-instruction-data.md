# ADR-0017: The layout gives a program its own key and its instruction data, and a package's doc lines are prose

Status: Accepted, by the owner

## Context

A program on Solana learns its own key and its instruction data only from its input: Agave writes the data's length,
the data and the program's key at the end of the buffer, and account pointers after them when
`direct_account_pointers_in_program_input` is on (Agave v4.5.0 `program-runtime/src/serialization.rs`, lines 436 to
438 and 601 to 621), and Solana's own entrypoint reads them from there (`solana-program-entrypoint` 3.1.1,
`src/lib.rs`, lines 384 to 392 and 493 to 498). The layout that the loader gives every program (seam S3, ADR-0011, as
ADR-0014 extends it) points to each place's fields but to neither of these. The model cuts the last region into
statics at its multiples of 8, so the key's last bytes can lie in a static of their own (ADR-0011, details section
3), and one pointer cannot reach both. So the counter cannot check that the program owns its account, which
RQ-PLAT-014 asks and ADR-0014 leaves to the program. Separately, seam S6 asks each MIR function's doc line to give
the Rattle source it stands for, which `tools/check-comments` refuses as commented-out code, and its example's `main`
has the id 0, which Rattle's link refuses as one of its built-in ids (`rattle/logic/statements/src/Linking/Staged.antt`,
lines 73 to 83). RQ-PLAT-004, RQ-PLAT-014, RQ-PLAT-033; HZ-2, HZ-6.

## Options

### (i) Cut the last region so that the key lies in one static
Cost: the loader's cut, its conformance reading and the admission of the placement written again, and a pointer and
a size for the instruction data in the layout. Proof: the admission proof redone. Risk: HZ-2 in the statics that the
vectors judge. Rules out nothing.

### (ii) The layout holds the key, as 4 words, and a pointer and a size for the instruction data
The loader writes the key's 32 bytes as 4 words, each 8 bytes least significant first, as it writes every word, and
a pointer to where the instruction data starts with its size, before the count of the statics that a reply may fill.
The data always lies in one static: in the aligned layout the last region's words, since the key's 32 bytes follow
it, and in the old layout the region's one static. Cost: `spec/solana/src/Layout.antt` and the loader's
`layout_words`, the facts that build a layout by hand, and S3's table; the rows read the layout through its one
definition (RQ-PLAT-033), so none changes. Proof: kept. Risk: the key is the loader's copy, so a fact pins it to the
input's on the hand-checked inputs. Rules out nothing; the layout grows by 48 bytes.

### (iii) The program walks its statics back from the end
Cost: a search that tells the account pointers from the key by their sizes, in every program and its proof. Risk:
HZ-2, an input where the sizes mislead. Rules out a short proof of any program that checks an owner.

### (iv) A key fixed in the program, and the claim assumes that the input's key is it
Cost: none in the model. Risk: HZ-6; it narrows the inputs a guarantee covers. Rules out proving a program for any
key it is deployed at.

## Decision

(ii): the statics and what the vectors judge stay as they are, and every program reads its key and its instruction
data as it reads a place's fields. With it, S3 and S6 change in the same branch:

- **S3.** The layout's words for `s` statics and `p` places are, after the places' fields: the program's key, 4 words
  from `2 + 2s + 7p`; the instruction data's start, 0 if it has no bytes, at `6 + 2s + 7p`, and its size, at
  `7 + 2s + 7p`; then the count `f` of the statics that a reply may fill, at `8 + 2s + 7p`, and their starts and
  sizes. `invoke`'s list stays the last `2f` words, and `finish`'s the words from 2.
- **S6.** A function's doc line is prose that says what it does, never the Rattle source it stands for, which
  `check-comments` refuses. The example's `main` takes the id 31, as `rattle/logic/statements/tests/src/System/Exits.antt`
  does, clear of Rattle's built-in ids. Its Names section says that a module never has its library's name, which AnTT
  refuses as unusable (`antt/docs/packaging.md`, line 360).

## What it makes harder

- Every hand-built layout in the facts grows by 6 words. The layout at 255 places is 4,352 words, 34,816 bytes.
- The backend writes 6 more words at entry, and a program trusts the loader's copy of its key.

## What would change our mind

- A vector or a validator whose program reads another key than the one these words hold.
- Rattle giving a static a shape that spans two of the model's statics, so that (i) costs no proof.

## Sources

Agave `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`; `solana-program-entrypoint` 3.1.1 from crates.io,
the version that Agave's `Cargo.lock` pins; Rattle `3237c1496bb7566637d2bacf51c67d8c984d4e56`, its paths from
`rattle/`, and `antt/docs/packaging.md`. ADR-0011, ADR-0014 and their details; seams S3 and S6.
