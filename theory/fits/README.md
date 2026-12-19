# Fits of Solana's signatures to their rows

Proofs that each signature a crate on Solana may assume fits its row of Solana's system-call table, as Rattle's
`HasCallAs` states it (`rattle/logic/specs/src/SystemCalls.antt`, lines 625 to 642), and as Linux's host proves of its
own (`rattle/logic/linux/host/src/Proofs.antt`, lines 738 to 743). The signatures are those of
`spec/solana/signatures/src`, which the patched copy of Rattle holds (ADR-0012); the rows are `spec/solana`'s
`solana_calls`. A fit is what the link asks of a host for each call a crate makes, as the host fact
`fact_for_call name` (`rattle/logic/descriptions/src/Linking/HostFacts.antt`, lines 54 to 68).

| File | What it proves |
|---|---|
| `src/Rows.antt` | `FitsRow`, and a fit for each signature but `invoke`'s: `report`, `log`, `set_return_data`, `get_return_data`, `finish` and `exit` |
| `src/Invoke.antt` | The fit of `invoke`'s signature, in the shape `updates_list` that patch 0002 adds (ADR-0014) |
| `src/Lists.antt` | That a row reads back every list of buffers in Rattle's form, and that an answer of 0 has used no bytes |
| `tests/src/Signatures.antt` | That every signature of the library's whole list fits its row |

Each fit shows, for its name: that the table gives the row; that the signature's arguments give the row's footprint
and load nothing, or for `finish` and `invoke` the list that Rattle's form describes, and that `invoke` sends its four
buffers and each static of the list and fills each static of the list; that what the signature lets a crate send, the
row accepts; that the row ends the program exactly when the signature says; and that every reply the row allows is an
answer the signature promises. `set_return_data`'s signature writes its row's test of what is sent again, since the
library of signatures cannot read `spec/solana`, and the fit shows that the two agree. `invoke`'s row accepts every
request, so its signature has no such test.

## Checking it

The project mounts `spec/solana` by a relative path, which `run-antt` resolves, as it runs a folder of this repository
at its place in the repository; the library of signatures exists only in the patched copy. From the repository's root:

```sh
RATTLE_COPY=<copy> toolchain/check-cases theory/fits
```

It checks `src` and `tests/src`, and shows that each case in `tests/broken/` is refused for the words in its `reason`,
beside a harmless twin that is accepted:

| Case | Its fault | Refused at |
|---|---|---|
| `a-signature-that-allows-more` | A signature of `set_return_data` that lets a crate send 1,025 bytes, one more than its row accepts | The test of what is sent: 1,024 expected, 1,025 found |
| `a-fit-with-another-row` | A fit of `log` that names `set_return_data`'s row | The row that the table gives `log` |
| `a-fit-that-fills-nothing` | `invoke`'s footprint as a shape that sends the list and fills nothing would state it | The statics filled: the list expected, none found |

## What it does not show

The fits are proved (T2) of the rows, not of Agave: the rows are trusted, and tier T0 until conformance vectors judge
them. There is no host for Solana yet, so no fit is yet a host fact that a link reads. A crate cannot yet use `invoke`
in a proof: it needs a lemma that the list it passes is the layout's, of at most 1,024 statics apart from it, and that
it holds the whole share of each, which is not written.
