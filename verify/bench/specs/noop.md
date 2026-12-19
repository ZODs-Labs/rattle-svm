# Noop

Group: micro. Taken from lean-svm's `Noop`.

## Accounts

Any, or none. The program reads none of them.

## Instruction

None. The cases write it as empty data.

## Checks

None: every run succeeds.

## Effects

No account changes, no log, no call and no return data.

## Benchmark cases

| Case | Shows |
|---|---|
| `succeeds-with-no-accounts` | The success with nothing given |
| `leaves-an-account-unchanged` | A writable account given is left as it was |
