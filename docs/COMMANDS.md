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
| Refuses an axiom, a hole or a native extension in an AnTT file or project file that `tools/allowed-axioms.txt` or `tools/allowed-native-extensions.txt` does not allow for that file | `tools/check-all check-proofs` | The repository root |
| Refuses a tracked file in `spec/` that no row of `docs/assurance/TRUSTED.md` names by its path or a folder below `spec/`, and a path that git does not track written as the first word of a code span in a row, a pin in the Version cell among them; it reads no other path | `tools/check-all check-trusted` | The repository root |
| Regenerates `docs/assurance/TRACE.md` from the requirements, hazards and nonconformances, the doc lines of tests and proofs, and commit trailers | `tools/trace` | The repository root |
| Checks that a Rattle checkout is at the commit and tree that `toolchain/rattle.rev` pins | `RATTLE_DIR=<checkout> toolchain/check-rattle` | The repository root. About 10 seconds |
| Makes the patched copy of Rattle: archives the pinned commit, applies `toolchain/patches/`, copies in Solana's libraries from `spec/solana`, runs Rattle's `generate.sh` in the toolchain's image and writes the copy's manifest | `RATTLE_DIR=<checkout> toolchain/copy-rattle <new folder outside every repository>` | The repository root. About 30 seconds and 800 MiB of disk; `toolchain/README.md`, The patched copy, gives its steps |
| Builds AnTT from the pinned Rattle checkout in a container pinned by digest, and records time, memory and the binaries' SHA-256 | `RATTLE_DIR=<checkout> TOOLCHAIN_OUT=<empty folder outside every repository> toolchain/build-antt` | The repository root. About 9 minutes, 9.4 GiB, 6 CPUs; the one command allowed past the 600-second limit |
| Checks an AnTT project with the built checker | `toolchain/run-antt <folder> antt check --no-cache src` | The repository root. A project mounts AnTT's library at `/rattle/antt/lib`. A folder of this repository runs at its place below `/work`, where only the top-level entries that git tracks are mounted, so a project may mount another folder of it by a relative path. `--mount-repository`, before the folder, also mounts the top-level entries that this repository's git tracks, read only, below `/repo`, for `toolchain/check-vectors` alone |
| Rechecks a theorem with AnTT's slow kernel | `ANTT_CACHE_DIR=<folder> toolchain/run-antt <folder> antt-core --kernel proved --show <name> /cache` | The repository root, after `antt check` has filled the cache |
| Checks an AnTT project on the patched copy of Rattle, which it mounts at `/rattle` only while its manifest holds | `RATTLE_COPY=<copy> toolchain/run-antt <folder> antt check --no-cache src` | The repository root, with `TOOLCHAIN_OUT` set; `RATTLE_DIR` is not read. Needed by a project that reaches Solana's signatures, such as `spec/solana/signatures/tests` |
| Runs the toolchain's own tests | `toolchain/tests/<name>.sh` | The repository root. Times are in `toolchain/README.md` |
| Checks an AnTT project's `src` and `tests/src`, and shows that each case below it is refused for the words in its `reason` beside a harmless twin that is accepted | `toolchain/check-cases <folder>` | The repository root, with `RATTLE_DIR` and `TOOLCHAIN_OUT` set as for `toolchain/run-antt`. `toolchain/README.md`, Cases, says what a case is |
| Checks the model on every serialization vector: writes each as a case, checks the cases with AnTT and rechecks their whole cache with the slow kernel, allowing no axiom, holds the report to the reader's counts and to `verify/vectors/known-refusals`, and removes what it wrote | `RATTLE_SVM_VECTORS=<folder> toolchain/check-vectors` | The repository root, with `RATTLE_DIR` and `TOOLCHAIN_OUT` set as for `toolchain/run-antt`. `toolchain/README.md`, Conformance, gives its steps |
| Runs one instruction of a program in LiteSVM and prints its trace in the format of seam S5 | `cargo run --locked -p litesvm-runner --bin simulate -- <request.jsonl> [<key>=<program.so>]...` | `verify/`, with `CARGO_TARGET_DIR` outside the repository |
| Prints the record of the environment that the simulator fixes | `cargo run --locked -p litesvm-runner --bin simulate -- --environment` | `verify/` |
| Lints and tests the simulator | `cargo fmt --check`, then `cargo clippy --locked --all-targets` and `cargo test --locked` | `verify/` |
| Fetches the conformance vectors at the pinned commits and checks their tree hashes | `RATTLE_SVM_VECTORS=<folder outside every repository> verify/vectors/fetch` | The repository root. About a minute the first time, ten seconds after |
| Tests the fetch against local repositories | `verify/vectors/test-fetch` | The repository root. About ten seconds |
| Fetches the benchmark's entrants at the commits in `verify/bench/pins` and checks their tree hashes | `RATTLE_SVM_BENCH=<folder outside every repository> verify/bench/fetch` | The repository root. It fills `$RATTLE_SVM_BENCH/entrants` |
| Tests the benchmark's fetch against a local repository | `verify/bench/test-fetch` | The repository root. A few seconds |
| Builds one entrant's programs with the toolchain it pins, in a pinned container, into `$RATTLE_SVM_BENCH/built/<entrant>`, with a manifest of their source and SHA-256 | `RATTLE_SVM_BENCH=<folder> verify/bench/build <entrant>` | The repository root, with Docker, which runs `linux/amd64` containers for rosetta. A run stopped by its deadline goes on when run again; `docs/bench.md` gives the entrants |
| Runs every built entry on the benchmark cases of its spec, and writes the run's record and table into a new folder | `cargo run --locked -p bench -- <built folder> <new folder>` | `verify/` |
| Runs one measured entry of each group in Mollusk's bencher and compares its compute units with the record's | `cargo run --locked -p cross-check -- <record.json> <built folder>` | `verify/` |
| Runs the planted faults on built programs | `cargo test --locked -p bench -- --include-ignored` | `verify/`, with `RATTLE_SVM_BENCH` set and `lean-svm-rust` built |
| Reads every serialization vector, or refuses it with a reason, and prints the counts | `cargo run --locked -p vectors --bin read-vectors -- "$RATTLE_SVM_VECTORS/test-vectors/stable/vm_serialization/fixtures"` | `verify/` |
| Prints, for each serialization vector that the reader reads, the name of its case module, how many declarations seam S7 fixes for it, and its claims | `cargo run --locked -p vectors --bin read-vectors -- --declarations "$RATTLE_SVM_VECTORS/test-vectors/stable/vm_serialization/fixtures"` | `verify/` |
| Writes each serialization vector that the reader reads as a case of seam S7, into a new folder outside every repository, and prints each refusal and the counts | `cargo run --locked -p vectors --bin write-cases -- "$RATTLE_SVM_VECTORS/test-vectors/stable/vm_serialization/fixtures" <new folder>` | `verify/`. `toolchain/check-vectors` runs it and removes the folder |
| Judges a conformance run: AnTT's report against the reader's declarations and the known refusals, giving the recheck's plan, and then the slow kernel's recheck of the cache for that plan | `cargo run --locked -p vectors --bin judge-cases -- report <declarations> <report> <known refusals>`, then `… -- recheck <declarations> <report> <known refusals> <cache files> <kernel output>` | `verify/`. `toolchain/check-vectors` runs it |
| Tests the reader, the writer and the judge, the runs over the pinned vectors included | `cargo test --locked -p vectors -- --include-ignored` | `verify/`, with `RATTLE_SVM_VECTORS` set |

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
