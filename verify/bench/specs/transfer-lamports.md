# Transfer lamports

Group: core. Taken from rosetta's `transfer-lamports`.

## Accounts

| Place | Role | Signs | Writable | Owner | Data |
|---|---|---|---|---|---|
| 0 | The source | Need not | Must | The program | Any |
| 1 | The destination | Need not | Must | Any | Any |

The source and the destination may be one account. Accounts after the second are not read.

## Instruction

| Field | Bytes | Meaning |
|---|---|---|
| Lamports | 8, little-endian | How many lamports to move |

The cases write the field as it is laid out above, so the written form is the 8 bytes.

## Checks

| Refused when | Error class |
|---|---|
| The instruction names fewer than two accounts | `missing-account` |
| The source is owned by another program | `wrong-owner` |
| The source or the destination is read-only | `read-only` |
| The source holds fewer lamports than the instruction moves | `insufficient-funds` |
| The instruction's data is not 8 bytes | `invalid-instruction` |

## Effects

The source holds that many lamports fewer and the destination that many more; an account moved to itself is unchanged.
A source left with no lamports is no longer held. Every other field is unchanged. No log, no call and no return data.

## Benchmark cases

| Case | Shows |
|---|---|
| `moves-lamports` | The success |
| `moves-every-lamport` | The source emptied |
| `moves-nothing-from-an-account-to-itself` | The source as the destination |
| `refuses-one-account` | The first check |
| `refuses-a-source-owned-by-another-program` | The second |
| `refuses-a-read-only-source` | The third, on the source |
| `refuses-a-read-only-destination` | The third, on the destination |
| `refuses-more-than-the-source-holds` | The fourth, one lamport over |
| `refuses-an-amount-of-four-bytes` | The fifth, on 4 bytes |
| `refuses-an-amount-of-nine-bytes` | The fifth, on 9 bytes |
