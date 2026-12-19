# Counter

Group: core. Taken from lean-svm's `Counter`, its increment, with the rule that RQ-PLAT-014 states for our own counter.

## Accounts

| Place | Role | Signs | Writable | Owner | Data |
|---|---|---|---|---|---|
| 0 | The counter | Need not | Must | The program | At least 8 bytes. The count is the first 8, a little-endian 64-bit integer |

An account passed more than once is one account, counted once. Accounts after the first are not read.

## Instruction

Increment, with no fields. The cases write it as empty data.

## Checks

| Refused when | Error class |
|---|---|
| The instruction names no account | `missing-account` |
| The account is read-only | `read-only` |
| The account is owned by another program | `wrong-owner` |
| The account's data is shorter than 8 bytes | `too-small` |
| The count is 2^64 - 1 | `overflow` |

## Effects

The count is one more. Every other byte of every account is unchanged. No log, no call and no return data.

## Benchmark cases

| Case | Shows |
|---|---|
| `increments-the-count` | The success, on 8 bytes of data |
| `increments-a-count-followed-by-more-data` | Data longer than 8 bytes: only the count changes |
| `counts-an-account-passed-twice-once` | The account passed twice |
| `refuses-no-account` | The first check |
| `refuses-a-read-only-account` | The second |
| `refuses-an-account-owned-by-another-program` | The third |
| `refuses-data-shorter-than-eight-bytes` | The fourth, on 7 bytes |
| `refuses-the-largest-count` | The fifth |
