# Commands

Every command this repository uses: what it does and where it runs. A change that adds a command, or changes one,
edits this file in the same branch.

On a machine that limits how many heavy jobs may run at once, every build, test suite, check and proof runs under
that limiter, with a deadline.

## Ours

| What it does | Command | Where it runs |
|---|---|---|
| Runs every check of the standard, prints which ran, passed, failed or were skipped, and succeeds only when every check ran and passed | `tools/check-all` | The repository root |
| Runs only the checks named | `tools/check-all check-layers check-trace` | The repository root |
| Regenerates `docs/assurance/TRACE.md` from the requirements, hazards and nonconformances, the doc lines of tests and proofs, and commit trailers | `tools/trace` | The repository root |

Both are short POSIX `sh` wrappers around the Rust workspace in `tools/`, built with `--locked`.

## Upstream

Rattle is pinned to commit `3237c1496bb7566637d2bacf51c67d8c984d4e56` of `anthropics/rattle`. These commands come
from its own documentation at that commit.

| What it does | Command | Where it runs | Source |
|---|---|---|---|
| Builds AnTT, the proof checker: 15 to 18 minutes, much of it on one thread, and 9 GiB | `cargo build --release -p antt -p antt-core` | `antt/` of the Rattle checkout | `antt/docs/overview.md`, Where to go next |
| Checks an AnTT project from scratch, reading nothing from the cache and writing nothing to it | `antt check --no-cache src` | The project's folder | `antt/docs/layout.md`, Build, test, try |
| Builds the Rattle compiler from source: four to six hours on 12 cores with 32 GiB, on x86-64 Linux with AVX2 | `./bootstrap.sh` | `rattle/` of the Rattle checkout | `rattle/README.md`, Getting started and Building from source |
| Builds without proofs, and without Bazel. Rattle makes no guarantees for such a build | `rattle build --unproved ...` | A Rattle crate | `rattle/README.md`, Building without proofs; `rattle/docs/REFERENCE.md`, A crate |
| Rechecks only what changed, and with `--only` just the functions named and those they use. It gives no verdict | `bazel run //PACKAGE:NAME.dev -- --only PREFIX` | A Rattle crate | `rattle/docs/REFERENCE.md`, A crate; `rattle/docs/BY_HAND.md`, The script |
| Verifies a crate fully. Bazel's exit status is the verdict, not the files left behind | `bazel build //PACKAGE:NAME` | A Rattle crate | `rattle/docs/REFERENCE.md`, A crate |
