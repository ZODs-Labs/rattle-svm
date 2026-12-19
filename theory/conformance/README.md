# The conformance harness

What judges our model of Solana on a case of seam S7 (`docs/seams/cases.md`), as ADR-0010 decides: the types that a
case is written in, the loader's input for a case, XXH64, and the five comparators that decide a case's claims.
`toolchain/check-vectors` writes a case for every serialization vector, mounts this project, and has AnTT decide each
claim by evaluation. Nothing here lays out an input: every comparator reads the loader through the interface that
`spec/solana/README.md` names, under What the conformance harness reads.

## Checking it

From the repository's root, with `RATTLE_DIR` and `TOOLCHAIN_OUT` set as for `toolchain/run-antt`:

| What it does | Command |
|---|---|
| Checks the harness, and its facts in `tests/` | `toolchain/check-cases theory/conformance` |
| Checks the model on every serialization vector at the pin, through this harness | `RATTLE_SVM_VECTORS=<folder> toolchain/check-vectors` |

The project mounts `spec/solana` by a relative path, which `run-antt` resolves, as it runs a folder of this repository
at its place in the repository (`toolchain/README.md`, Commands).

## What each module holds

| Module | Holds |
|---|---|
| `Case` | The records and the data type of seam S7, field for field |
| `LoaderInput` | `input_of`: the loader's `Input` for a case, field by field, then compiled by `as_compiled` |
| `Xxh64` | XXH64 with seed 0, step by step as xxHash's specification describes it |
| `Comparators` | The five comparators, each `Case → Bool` |

`input_of` compiles the instruction because a vector records each place's flags before Agave merges them: both
vectors' harnesses compile the instruction alone into a message, which ORs a repeated account's flags and demotes the
program's own account (`docs/vectors.md`, Serialization vectors; `spec/solana/README.md`, Flags). So the model is
judged on the input that a validator gives the program.

| Comparator | Reads from `spec/solana/src/Loader.antt` | True when |
|---|---|---|
| `may_give_input` | `solana_loader.may_give` | The loader may give the case's input |
| `gives_recorded_hash` | `serialized_buffer` | The case is serialized, and the XXH64 of the buffer is the recorded one |
| `gives_recorded_regions` | `regions` | The case is serialized, and the regions are the recorded ones, in order: address, size and whether the program may write it |
| `gives_recorded_addresses` | `account_addresses` | The case is serialized, and each place's key, owner, lamports and data addresses and original data length are the recorded ones, in order |
| `gives_data_region_bytes` | `data_region_bytes` | The case is serialized, and each place's data static holds exactly the bytes that the case lists for it |

Lists compare by Rattle's `pairwise` (`rattle/logic/guarantees/typecheck/src/OpenTerms.antt`), so lists of two
lengths differ. Bytes compare by the model's `same_bytes`.

## XXH64

`src/Xxh64.antt` follows `doc/xxhash_spec.md` of `Cyan4973/xxHash` at tag `v0.8.4`, commit
`c87183a77d67f7d37e3d2d1b7eaac5e7c695e4f0`, section XXH64 Algorithm Description, steps 1 to 6, with seed 0, which is
the hash that a serialization vector records (`docs/vectors.md`). It reads a run of bytes as a number with the model's
`le_value`. `tests/src/Hashes.antt` checks it against xxHash's published values for seed 0, on the sanity buffer that
xxHash's own check generates (`cli/xsum_sanity_check.c`, lines 38 to 57 and 113 to 123; `tests/sanity_test_vectors.h`,
lines 8421 and 8485): 0, 1, 4, 14, 32, 64 and 222 bytes, which reach every step and every kind of tail.

## The facts in `tests/`

Our own data, never a vector's. Every fact is decided by `refl`.

- `Hashes`: XXH64 at the seven published values above.
- `Case_0123456789abcdef0123456789abcdef01234567_7` and `Case_fedcba9876543210fedcba9876543210fedcba98_8`: the two
  examples of seam S7, as `write-cases` would print them, so the seam's text is checked against this harness. The first
  has the XXH64 of its buffer where the seam has a made-up hash: the 154 bytes that Agave v4.5.0's aligned layout gives
  it, worked out by hand in the shape of the first vector of `docs/vectors.md`, Three vectors checked by hand, and
  hashed by an implementation of XXH64 apart from this one, which gives the seven published values. All five
  comparators accept it, and each twin is refused. The second fails, as its program is no account.
- `Pointered`: a case with account pointers on, the program's account first and the one place naming the other, which
  all five comparators accept. Its 168 bytes, ending with zeros to a multiple of 8 and the place's entry address, were
  worked out by hand in the shape of the third vector of `docs/vectors.md` and hashed as the first example's were.
- `Judging`: for each comparator, cases that it refuses beside the first example, each recording one value otherwise
  than the model gives it where no twin does: a hash, a region's writability or address, each field address, the
  original length, another account's bytes, a byte left out; and, for each of the three that compare lists, a list
  shorter and a list longer than the model's. Each comparator but `may_give_input` refuses the case that fails.
  `input_of` copies each field of the pointered case, where every field holds a value other than its default in some
  account or place, and compiles places that the vectors record before Agave merges them, which `may_give_input` then
  accepts.

The loader's own negative facts, one for each clause that `may_give` refuses, are in `spec/solana/tests/src/Giving.antt`
and are not repeated here.

## What the facts do not show

They show that the comparators compare what they name, on our inputs. That the model agrees with validators is the
conformance run's to show, on the vectors. A hash claim passes two buffers whose XXH64 values collide, and it is the
only claim on the buffer's bytes. The hashes of the first example and the pointered case rest on reading Agave's
layout by hand, as `spec/solana/tests/src/Layouts.antt` does, not on a validator.
