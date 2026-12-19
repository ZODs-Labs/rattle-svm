# Compare keys

Group: micro. Taken from rosetta's `pubkey`, which compares two keys of its input: the first account's key and that
account's owner.

## Accounts

| Place | Role | Signs | Writable | Owner | Data |
|---|---|---|---|---|---|
| 0 | The account compared | Need not | Need not | Itself, for a success | Any |

A run with no account is outside this spec: the program reads its first account without checking that there is one.

## Instruction

None. The cases write it as empty data.

## Checks

| Refused when | Error class |
|---|---|
| The account's owner is not its own key | `wrong-owner` |

## Effects

No account changes, no log, no call and no return data.

## Benchmark cases

| Case | Shows |
|---|---|
| `accepts-an-account-that-owns-itself` | The success |
| `accepts-a-writable-signing-account-that-owns-itself` | The success, whatever the account's flags |
| `refuses-an-account-owned-by-another-key` | The check |
