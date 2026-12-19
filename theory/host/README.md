# Solana as a host

Rattle's statements route turns a crate's proved theorem into a program's correctness on a host: a `Host` (target,
limits, system-call table) and a `KnownHost` (a valid target, no foreign code, a loader the link knows, and the facts
the host gives). `linked_correctly` (`rattle/logic/statements/tests/src/InStages.antt`, line 87) then gives
`ProgramIsCorrect`, whose `correct` is `IsVerified`'s. This project gives those pieces for Solana, as
`rattle/logic/linux/host` gives them for Linux.

| Module | What it gives |
|---|---|
| `src/Host.antt` | `solana_host`: `spec/solana`'s target `solana`, limits `solana_limits` and table `solana_calls` |
| `src/Facts.antt` | Facts 0 to 3 and 6, the first two from `spec/solana`'s `TargetFacts`, and for each of the seven rows the fact that its signature fits it, from `theory/fits` |
| `src/Loader.antt` | `solana_launcher` (input, `solana_loader` and `spec/solana`'s `model_of`), `solana_fits`, what the link checks of a program, `InputsLoad`, what is still owed of the input's statics, and `known_solana_loader` |
| `src/Known.antt` | `known_solana`, the `KnownHost`, with `spec/solana`'s proof that the target is valid |
| `tests/src/Witness.antt` | Two programs verified on Solana through the host: `main` exiting with status 1, and `main` returning 7 under a claim that reads the input's model |

## Tiers

The host and both witnesses' `IsVerified` are proved against the model (T2), given `InputsLoad`: each statement
takes it as an argument, so none holds without it. That the model is Solana's rests on `spec/solana` and its
conformance vectors.

## What it assumes

Every guarantee through this host assumes `InputsLoad`, which is not proved. It says that on a program that
`solana_fits`, whose own statics load wherever they are placed, some input that the loader may give starts the
program, and every input that starts it loads wherever its statics are placed: that the input's statics have distinct
ids, a layout and first values that encode. The host proves the rest of what the link asks of a loader: the layout's
id is free in any program that fits, and the program's own statics load alone.

`solana_fits`, which the link checks by computation, is what keeps `InputsLoad` true. As Linux's `inputs_fit` does, it
asks that:

- no static of the program has an id that the loader gives, from the layout's, 3,000, to 4,024: the layout and at
  most 1,024 statics of the input. A compiled crate's ids are above Rattle's reserved ones, from 65,536 up
  (`NoneIsReserved`, `rattle/logic/generated/src/Guards.antt`, lines 42 to 46), so its statics meet this;
- types may nest at least once, a type may be as large as 2^35 bytes, and a word is 8 bytes, so a 32-bit program does
  not fit;
- the statics of the smallest input, the program's own account alone, fit beside the program's own.

## What it does not give

- **A crate cannot read its input yet.** The loader shares no static, so `main` holds no part of the input, and a
  claim can say of the model only what holds of every model. A share of the layout, the loader's one export, needs a
  type whose meaning owns the input's statics, and the link accepts a loader's type only if Rattle's
  `in_every_program` lists it (`rattle/logic/descriptions/src/Crate.antt`, lines 230 to 237;
  `KnownLoader.uses_are_listed`, `rattle/logic/statements/src/Linking/Launching.antt`, line 114).
- **RQ-PLAT-011**, one `finish` on success and none on failure, is not the host's to prove: a program's claim says it
  (`EndsByFinish`), and its proof shows it.
- Facts 4 and 5, mapping and threads, which Solana has not. A crate that asks for either does not link.

## Checking it

It mounts `spec/solana` and `theory/fits` by relative paths, and reaches Solana's signatures, so it checks from the
repository's root on the patched copy:

```sh
RATTLE_COPY=<copy> toolchain/check-cases theory/host
```

`tests/broken/a-call-fact-from-another-row` gives `exit` a fact made from the fit of `log`'s row, which is refused,
beside a fact made from `exit`'s own fit, which is accepted.
