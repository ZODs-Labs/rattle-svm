# toolchain

Every proof verdict of this repository comes from AnTT, Rattle's proof checker. This folder builds AnTT from the one
Rattle commit we pin, inside a container image pinned by digest, and runs the programs it built. Every claim on this
page is tier T1 (tested): it rests on a command below and on its recorded output.

## Files

| File | What it does |
|---|---|
| `rattle.rev` | The Rattle commit, and the SHA-256 that `tree-hash` gives for its files |
| `patches/` | The numbered patches to Rattle that the patched copy applies, each with its reason at the top |
| `antt.sha256` | The SHA-256 of `antt` and `antt-core` that the pinned commit builds into, for each platform |
| `tree-hash DIR` | Prints the SHA-256 of the files and links under `DIR`, leaving out `DIR/.git` |
| `check-rattle` | Prints the path of the checkout in `RATTLE_DIR`, or refuses it unless it is exactly what `rattle.rev` pins |
| `Dockerfile` | The image: the base image by digest, Rust by its dated toolchain name |
| `measure COMMAND...` | Inside the image: runs `COMMAND`, then prints its exit status, wall time and the container's peak memory |
| `check-overflow-checks LOG` | Refuses a log of `cargo build -v` in which a crate was compiled without overflow checks |
| `host.sh` | Sourced by every script here that runs on the host: the container's share of the machine, and where outputs may go |
| `build-antt` | Builds `antt` and `antt-core` in the image, into `TOOLCHAIN_OUT` |
| `run-antt FOLDER PROGRAM [ARGUMENT...]` | Runs the built `antt` or `antt-core` in `FOLDER`, in the image, on the checkout or on the patched copy |
| `check-cases FOLDER` | Checks the AnTT project in `FOLDER`, its `src` and `tests/src`, and each case below it, by `run-antt`: see Cases |
| `copy-rattle COPY` | Makes the patched copy of Rattle and its manifest in the new folder `COPY`: see The patched copy |
| `copy.sha256` | The tree hash of the patched copy that `copy-rattle` makes from the pin, the patches and `spec/solana`, for each platform |
| `copy.sh` | Sourced by `copy-rattle` and `run-antt`: the libraries of `spec/solana` that the copy holds, the order of the patches, the check of the project file that a patch gives a library, a copy's manifest as its inputs give it, and the check of a copy against the pin and the manifest |
| `tests/` | A test for each script above, and the false proofs that the checker must refuse |

## The pin

`rattle.rev` names Rattle commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`. Git names a commit by SHA-1, which can
collide, so the pin also holds the tree hash: the SHA-256 of a listing of the files with one line each, sorted by
path. A line is `f HASH  PATH` for a file, `x HASH  PATH` for a file its owner may execute, and `l HASH  PATH` for a
symbolic link, where `HASH` is the SHA-256 of the file's bytes or of the link's target. Directories, modification
times and other permission bits are not in it. `tree-hash` reads the files on disk, not git's objects, so what might
collide is SHA-256 alone; git's SHA-1 only names the commit that `HEAD` must be.

The pinned value, `a9ef47d89872178340b7eb9801adf024167c5e5df9acd9d22dff80b20721257c`, was computed three ways, once
each, and agreed: on the checkout with macOS's `find`, `sort` and `sha256sum`; on a fresh unpacking of
`git archive 3237c1496bb7566637d2bacf51c67d8c984d4e56`; and on the checkout from inside the image, with GNU findutils
4.10.0 and coreutils 9.7.

`check-rattle` refuses, each with its own message: `RATTLE_DIR` unset; not a folder; not the top folder of a git
checkout; a commit other than the pinned one; changes to tracked files; files that git does not track, ignored ones
included; and files whose tree hash differs although git shows no change, as after `git update-index --skip-worktree`.
It runs `git status` with `GIT_OPTIONAL_LOCKS=0`, so it never writes to the checkout.

## The image

`Dockerfile` starts from `rust:1.100.1-slim-trixie`, named by the digest of its multi-platform index. That image
already holds rustup, gcc (which builds mimalloc) and the C library headers, so no system package is fetched. Rust
comes by the toolchain name in Rattle's own `antt/rust-toolchain.toml`, `nightly-2026-08-15`, which `build-antt` reads
from the verified checkout and passes in. The image's rustup, 1.29.4, checks each component it fetches against the
SHA-256 that the toolchain's channel manifest lists (rustup's `src/dist/manifestation.rs`, `ComponentBinary::download`,
and `src/dist/download.rs`, which fails with `ChecksumFailed`); it checks the manifest itself only against a `.sha256`
file from the same server (`dl_v2_manifest` and `download_and_check` there). Afterwards rustup may neither install another toolchain nor update itself.

## Commands

```sh
export RATTLE_DIR=/path/to/rattle               # a clean checkout at the commit in rattle.rev
export TOOLCHAIN_OUT=/path/outside/every/repo   # an empty or new folder

toolchain/build-antt
toolchain/run-antt "$RATTLE_DIR/antt/lib" antt check --no-cache src

mkdir /path/to/cache
ANTT_CACHE_DIR=/path/to/cache toolchain/run-antt "$RATTLE_DIR/antt/lib" antt check src
ANTT_CACHE_DIR=/path/to/cache toolchain/run-antt "$RATTLE_DIR/antt/lib" \
  antt-core --kernel proved --show std.Nat.add_comm /cache
```

`build-antt` verifies the checkout, mounts it read only, fetches the crates that `Cargo.lock` pins, and then runs
`cargo build --offline --locked --release --verbose -p antt -p antt-core` with no network, limited to 6 CPUs and
16 GiB. Every output, the crate cache included, goes to `TOOLCHAIN_OUT`, which must lie outside the Rattle checkout
and this repository and be empty or new, and the image is built with `--no-cache`: each build starts clean. The build
fails unless every rustc command in its log turned overflow checks on, which AnTT's README asks of every host, since
wrapping arithmetic could yield a proof of false. `check-overflow-checks` reads the flags as rustc does (the rustc
book, "Codegen options"; `parse_bool` and the lookup that takes `-` for `_` in rustc's
`compiler/rustc_session/src/options.rs`): `-C`, `-C` with no space, `--codegen` and `--codegen=`; `overflow_checks`
for `overflow-checks`; `y`, `yes`, `on`, `true` or no value for on, and `n`, `no`, `off`, `false` for off; the last
`overflow-checks` deciding, and `debug-assertions` only where there is none. It refuses a command that names neither,
which rustc would decide by its optimisation level, and one that reads flags from an argument file. gcc gets
`SOURCE_DATE_EPOCH=0`, because mimalloc's C code holds `__DATE__` and `__TIME__`, which gcc then takes from it (the GCC
manual, "Environment Variables Affecting GCC"). It leaves `bin/antt`, `bin/antt-core`, their SHA-256 in `bin.sha256`,
the image's id in `image.id`, a copy of `rattle.rev`, and the logs `image.log`, `fetch.log` and `build.log`, whose
`measure:` line records the build's time and memory. It fails if the programs' SHA-256 differ from those that
`antt.sha256` pins for docker's platform, or if that platform has no pins; it prints what it made either way. The image is tagged `rattle-svm-toolchain:` and 16 hex digits of the SHA-256 of
the path of `TOOLCHAIN_OUT`, and stays until `docker image rm "$(cat "$TOOLCHAIN_OUT/image.id")"` removes it.

Every `docker build` and `docker run` names the platform that docker runs natively, as `docker version` gives it
(`linux/arm64` here), so that the base image's variant is never chosen by default. `antt.sha256` pins programs for
`linux/arm64` alone, from builds 3, 4 and 5 below. To add a platform, build on it twice from clean, and pin what both
builds made once they agree.

`run-antt` verifies the checkout again and checks the build's pin against `rattle.rev`. It then copies `bin/antt` and
`bin/antt-core` out of `TOOLCHAIN_OUT`, refuses them unless their SHA-256 are those that `antt.sha256` pins for
docker's platform, and runs the copies, so that what runs is what was hashed. Nothing in `TOOLCHAIN_OUT` vouches for
the programs: an attack forged a folder whose `bin.sha256` matched its own scripts, and `tests/run-antt.sh` keeps it.
The program runs with no network and the same limits, in the base image that `Dockerfile` names by digest, under this
folder's `measure`: the build's image, `image.id` and `bin.sha256` take no part. In the container the
Rattle checkout is `/rattle`, read only, so a project mounts AnTT's library as `/rattle/antt/lib`, never by a host
path. `FOLDER` is `/work`, read only, unless it lies in the checkout or in this repository, where it runs at its own
place: under `/rattle`, since AnTT's library is made of links into the checkout's `third_party` folder, or below
`/work`, so that a project here may mount another folder of the repository by a relative path, as
`theory/conformance` mounts `spec/solana`. Of this repository the container sees only the top-level entries that git
tracks at `HEAD`, each mounted read only at its place below `/work`; `.git` and every top-level file or folder that git
does not track, such as private notes, stay out, and a `FOLDER` below one of those is refused. The cache is `/cache`:
the folder that `ANTT_CACHE_DIR` names, which `antt-core` can then recheck, or else a new folder under `TMPDIR`,
removed afterwards with the copies. The container is created under the name of that folder of copies, and only then
started. A signal that stops the docker client, such as a deadline's `timeout` sends, leaves its container running
with the copies mounted, so on SIGTERM, SIGINT or SIGHUP `run-antt` removes the container by its name, running or
not, reaps the client, removes the copies and exits with 143, 130 or 129. Under a job limiter such as `heavy`, which
runs its job as a background job of a shell, SIGINT is ignored from the start, and a shell cannot trap a signal that
was ignored when it started, so there SIGTERM and SIGHUP are what stop `run-antt`. `check-vectors` runs each call
under `timeout --foreground`, which stays in its process group, so a deadline on the whole run reaches each `run-antt`
too. With `--mount-repository` before `FOLDER`, which `check-vectors` alone passes (ADR-0010), this repository is
mounted too below `/repo`, by the same rule as below `/work`: each top-level entry that git tracks at `HEAD`, read only,
at its place, and nothing else, so that the cases' project can mount the harness in `theory/conformance` by an
absolute path while `.git` and untracked notes stay out. Those entries are the working tree, which nothing here
verifies, so `check-vectors` refuses to run while `theory/` or `spec/` holds a change; no tracked project file may
name `/repo`.
The verification costs about ten seconds, most of it the tree hash. The two that run many checks,
`tests/run-antt.sh` and `check-cases`, verify the checkout once and set `RATTLE_CHECKED` to what `check-rattle`
printed for their own calls, and `run-antt` skips the check while it equals the absolute path of `RATTLE_DIR`. It
is internal to those two: anyone can set it, so no other caller should. A check per call would
not be safer, since the checkout can change during a single run as well.

`antt-core --kernel proved` rechecks the items that `antt check` wrote with AnTT's slow kernel, and prints the
statement of the theorem it is asked to show. AnTT's README, under "Trusted base" and in its footnote 5, says that
this kernel was verified through Aeneas: that the axiom-free definitions its rules accept have a model, so include no
proof of false; that the proof does not cover the code around those rules; and that the proof is not published.
`antt-core` reads no project file, so a project's native extensions and axioms are named again on its command line,
as `--allow-native-ext nat`.

### Tests

| Command | Needs | Time |
|---|---|---|
| `toolchain/tests/tree-hash.sh` | | 1 s |
| `toolchain/tests/check-overflow-checks.sh` | | 1 s |
| `toolchain/tests/copy-rattle.sh` | Runs a copy of this folder whose `check-rattle` and docker are stubs, on a stand-in Rattle that it makes with git, under `TMPDIR` | 4 s |
| `toolchain/tests/measure.sh` | docker | 3 s |
| `toolchain/tests/check-rattle.sh` | `RATTLE_DIR`; clones it under `TMPDIR` | 57 s |
| `toolchain/tests/build-antt.sh` | `RATTLE_DIR`; clones it under `TMPDIR`, and runs a copy of this folder whose `antt.sha256` pins what a docker that records its calls and plays back a build log makes | 141 s |
| `toolchain/tests/run-antt.sh` | `RATTLE_DIR`, a `TOOLCHAIN_OUT` whose programs `antt.sha256` pins, and `perl`, which gives `run-antt` SIGINT at its default; changes only copies, under `TMPDIR`, and records the container's arguments with a docker of its own, and with one that signals `run-antt` while its container runs | 10 s |
| `toolchain/tests/check-cases.sh` | Runs a copy of this folder whose `run-antt` and `check-rattle` are stubs, under `TMPDIR` | 1 s |
| `toolchain/tests/false-proofs.sh` | `RATTLE_DIR`, `TOOLCHAIN_OUT` | 11 s |
| `toolchain/tests/check-vectors.sh` | Runs a copy of this folder in a git repository of its own under `TMPDIR`, whose fetch, `cargo`, the three programs of `verify/vectors`, `run-antt` and `check-rattle` are stubs | 4 s |

A test prints `ok` or `FAIL` and a sentence for each check, and exits with status 1 if any check failed. The times
are of one run each, with build 5 of the table under Measured.

## The patched copy

A crate on Solana is stated with Rattle's logic as numbered patches change it, applied to one copy of the pinned tree
(ADR-0012). `copy-rattle COPY` makes that copy in `COPY`, a new folder outside every repository, with `RATTLE_DIR` set
as for `build-antt`, and `jq` to read JSON. In order, it:

1. verifies the checkout with `check-rattle`;
2. unpacks `git archive` of the pinned commit into `COPY/tree`, and refuses it unless its tree hash is the one that
   `rattle.rev` pins, so that no replace ref, attribute or setting of git can change what was archived;
3. runs `git apply --check` and then `git apply` for each `patches/*.patch`, in the order of their names in the C
   locale, which `run-antt` takes too, and refuses a patch that does not apply exactly, with git's words;
4. for each library of `spec/solana` that `copy.sh` names, so far `signatures`, refuses unless a patch has given
   `rattle/logic/solana/NAME/antt-project.json` and none has written its `src/`, and copies `spec/solana/NAME/src`,
   which must exist, there, `src/` alone. It refuses that project file, which no other check of ours reads, unless
   it is a JSON object with a name, mounts and native extensions alone (so no axioms, and no `src` elsewhere), each
   mount resolves, as the file system resolves it, to a folder below `rattle/logic/` or AnTT's library in the copy,
   which is what the row of `spec/solana/` in `docs/ARCHITECTURE.md` allows, and `tools/allowed-native-extensions.txt`
   allows each native extension for `spec/solana/NAME/src/Lib.antt`;
5. runs Rattle's `rattle/bootstrap/mounts/generate.sh` in the copy, which writes `rattle/build/` into the tree it runs
   in, in the base image that `Dockerfile` names, with no network and `host.sh`'s limits, under `measure`;
6. writes `COPY/manifest`, and prints it, and then the line `PLATFORM  TREE-HASH` that pins it in `copy.sha256`,
   saying whether that file holds it already.

A copy that stops at any step is removed, since it has no manifest. The manifest has one line for each input, then
one for the tree:

```
commit 3237c1496bb7566637d2bacf51c67d8c984d4e56
patch SHA-256 0001-generated-logic-reads-solana-signatures.patch
signatures TREE-HASH
after-generate TREE-HASH
```

A `patch` line gives the SHA-256 of a patch's bytes and its name, one for each patch, in order. A library's line gives
its name and the tree hash of its source in `spec/solana`. The last gives the tree hash of `COPY/tree` after
`generate.sh`. Each is computed by `sha256sum` or `tree-hash`, from the files as they are on disk.

The copy does not vouch for itself: `copy.sha256` pins the tree hash of the copy for each platform, as `antt.sha256`
pins the programs, and changes with each change to a patch or a library of `spec/solana`, after `copy-rattle` has made
the copy anew. A copy made before such a change is refused, so each worktree, and each checker, makes the copy anew and
names it in `RATTLE_COPY`. When `RATTLE_COPY` names a copy, `run-antt` mounts its tree at `/rattle`, read only, in
place of the checkout. First it computes the manifest again, from `rattle.rev`, `patches/` and `spec/solana` as they
are then and from the copy's tree. It refuses the copy unless its tree hash is the one that `copy.sha256` pins for
docker's platform, and unless every line of the manifest is the one it computed; it quotes the first line that differs,
so the manifest serves to say what changed. It then reads nothing of the checkout, so it neither calls `check-rattle`
nor needs `RATTLE_DIR`. A `FOLDER` in the copy's tree runs at its place under `/rattle`, as a folder of the checkout
does. Each call pays for a tree hash of the copy; `check-cases` still verifies the checkout once, as before.

A project that reaches Solana's signatures through Rattle's generated logic, as `spec/solana/signatures/tests` does,
or that reads what `generate.sh` writes, is checked on the copy alone: the pinned tree has neither. Every other run,
this folder's tests among them, uses the checkout as before, with `RATTLE_COPY` unset; `spec/solana` checks on either.
In the container, the library made from `spec/solana/signatures/src` is `/rattle/rattle/logic/solana/signatures`, the
folder that the generated logic mounts. A project of ours names that path, never `spec/solana/signatures`, since AnTT
refuses two folders of one library (ADR-0012). `--mount-repository` and `RATTLE_COPY` combine, but `check-vectors`
unsets `RATTLE_COPY`, so the cases run on the checkout: nothing that they mount lies only in the copy, so far.

What is distributed is this repository, and so each patch, whose header states the change it makes: that meets
section 4(b) of the Apache License 2.0, Rattle's, for the patch. The copy, and anything built from it, is not
distributed. A copy that ever is must carry, in each file that a patch changes, a notice that says it was changed.

## Cases

A case is a folder with a file `reason`, beside two AnTT projects: `refused/`, which the checker must refuse, with
status 1 and the words in `reason`, and `twin/`, which it must accept. Status 3, a limit, is no refusal.
`check-cases FOLDER` checks `FOLDER/src` and `FOLDER/tests/src` where they exist, then every case below `FOLDER`,
and prints `ok` or `FAIL` for each as a test does. It checks each from `FOLDER`, so a case may mount the project in
`FOLDER` by a relative path, and in this repository any other folder of it (Commands, above).
It prints how many cases it found. It refuses a `FOLDER` that holds nothing to check, a `refused/` or `twin/` folder
with no `reason` beside it, whose case would go unchecked, and an empty `reason`, which any refusal would match.
`tests/false-proofs.sh` is `check-cases tests/false-proofs`.

## Conformance

`check-vectors` checks our model on every serialization vector at the pin, as ADR-0010 decides. It takes no argument,
and needs `RATTLE_SVM_VECTORS`, as `verify/vectors/fetch` does, `RATTLE_DIR` and `TOOLCHAIN_OUT`, as `run-antt` does,
and `cargo` for `verify/`. It unsets `RATTLE_COPY`: the cases mount nothing that only the patched copy holds, so they
run on the checkout until a case needs the copy. It runs the programs and moves files; the verdict is `judge-cases`'s,
in `verify/vectors`, which reads AnTT's report, the known refusals and the slow kernel's lines, and takes each case
module's count and claims from `read-vectors --declarations`, the reader's side, never from the writer's text
(ADR-0013). In order, it:

1. refuses vectors that `verify/vectors/fetch` does not verify, and any change, untracked file or ignored file under
   `theory/` or `spec/`, since `/repo` shows AnTT the working tree, which nothing verifies. It asks git as
   `tools/check` does, with no system or global configuration, with `--untracked-files=all`, which a repository's own
   `status.showUntrackedFiles` cannot hide, and refuses a tracked file there marked assume-unchanged or skip-worktree
   (`git ls-files -v`), whose change git would not show;
2. makes one new folder under `TMPDIR`, outside every repository, for the cases, their cache and its own files; fails
   unless the counts of `read-vectors` equal `verify/vectors/tests/golden/stable-vm-serialization.txt`, those recorded
   for the pinned vectors, which `docs/vectors.md` gives, so that a reader that reads fewer vectors fails; and runs
   `read-vectors --declarations` and `write-cases` over the same vectors;
3. checks the cases with `antt report src`, through `run-antt --mount-repository`, into the empty cache, under a
   deadline of 600 seconds, and fails on any status but 0 and 1, since a limit or a wrong call is no verdict;
4. has `judge-cases report` judge steps 5 and 6, and plan the recheck: the cache less the files of the modules with
   a refused claim. Such a file holds its module in part, which `antt-core` refuses, so the recheck leaves out all
   those modules' claims, whose count is printed. The recheck's folder holds a hard link to each other file of the
   cache, so nothing is copied. The slow kernel, `antt-core --kernel proved`, then checks every module file of that
   folder in one call. It reads no project file, so it is given exactly the native extensions that the cases' project
   names, `--allow-native-ext nat,char,string`, and it allows no axiom and shows no claim: it passes only if no item of
   the cache rests on an axiom, Rattle's logic and the model included, so no claim does (Rattle's
   `antt/crates/antt-core/src/lib.rs`, lines 7 and 8). `judge-cases recheck` reads the folder's names and the call's
   output, and the run fails unless the folder holds the file of each case module that the plan covers and none in
   part, the line for `/cache` says that it checked as many modules as the folder has files and left none unchecked,
   a line counts the items checked, and the last line is `passed`;
5. fails unless the report's modules of the library `Cases` are the root and one for each vector that the reader
   read; each admits or refuses exactly the declarations that the reader counts for it; none has a hole, an axiom, an
   undetermined declaration, an error outside any declaration, which AnTT counts in neither `admitted` nor
   `not_admitted` (`antt/docs/tooling.md`, line 350), or a declaration admitted by its signature alone, nor stopped
   early; and no file of the cases is no module, each named with AnTT's `file` and `why`;
6. fails unless the refused claims, each as its vector, the claim and the SHA-256 of AnTT's messages for it, equal the
   lines of `verify/vectors/known-refusals`: a refusal not listed, a listed one that passes and a listed one refused
   with another message each fail;
7. prints the commit, the reader's counts, the time and memory of the report and of the recheck, the recheck's lines
   for `/cache` and the items it checked, the case modules, the declarations admitted, the items and claims rechecked,
   the claims left out and those refused, each refusal with AnTT's message, and removes the folder.

**What the recheck costs.** One call of `antt-core` reads and checks the whole cache, Rattle's logic included: for the
cases of the 1,000 pinned vectors, 1,125 modules and 158,627 items, in 112.6 s with 1,974 MiB of peak anonymous
memory and 2,096 MiB of `memory.peak`, measured once on a cache that `antt report` had just filled. Asked to show a
claim, it also prints every item that the claim's statement mentions, so the calls that showed every claim of those
cases cost about 18 ms and 49 KB of output more for each; the recheck shows none.

`verify/vectors/known-refusals` holds one line for each claim that the model is known to fail: the vector's file name,
the claim, the SHA-256 in lowercase hex of the messages of AnTT's errors for that claim joined by line feeds, and the
nonconformance's ID in `docs/assurance/NONCONFORMANCES.md`, separated by single spaces. It is empty while none is
known, and a fix of the model removes its line.

**The runs** over the 1,000 pinned vectors, with the harness in `theory/conformance` and the loader in `spec/solana`,
were made four times, each under a deadline of 600 s, on the Mac of Measured below, and the last two passed. In each,
`judge-cases report` passed AnTT's report, which admitted the 120,596 declarations of the 1,000 case modules and the
root, refused none and had no file that is no module, and planned 15,000 claims, with no module in part. In the first,
every case module was checked by the kernel, and no declaration took more than 584,347 of its 50,000,000 steps.

| Run | Report | Slow kernel | Ended |
|---|---|---|---|
| First, showing 2,000 claims to a call | 27.9 s; 2,934 MiB, `memory.peak` 3,726 MiB | Call 1 of 8, 2,000 claims: exit 0 in 147.4 s with 2,136 MiB; 98 MB of output | At the deadline, in a later call; its container and `run-antt`'s copies were left, and removed by hand |
| Second, showing claims in calls filled to the limit on arguments | 29.3 s; 2,911 MiB, `memory.peak` 3,030 MiB | Call 1 of 2, 8,493 claims: exit 0 in 264.3 s with 2,656 MiB; 414 MB of output. Call 2, 6,507 claims, was running at the deadline | At the deadline, during call 2; no container or folder of the run was left |
| Third, one call over the cache, allowing no axiom and showing no claim | 29.2 s; 2,915 MiB, `memory.peak` 3,410 MiB | 1,125 modules and 158,627 items checked, none left unchecked, `passed`, in 119.9 s with 1,975 MiB, `memory.peak` 2,097 MiB | Passed, in 189 s in all |
| Fourth, the same, with `run-antt` mounting only what git tracks and creating its container before it starts | 28.0 s; 2,900 MiB, `memory.peak` 3,448 MiB | The same counts, `passed`, in 120.6 s with 1,976 MiB, `memory.peak` 2,089 MiB | Passed, in 187 s in all |

In the third and fourth runs the slow kernel rechecked every item of the cache, and none rests on an axiom, so none of
the 15,000 claims does. `tests/check-vectors.sh` shows each step run in order with the arguments it must have, the recheck given
links to the cache's files and no copy, and each way the command fails, with stubs in place of the vectors, the build,
the container and the judge, whose own tests are in `verify/vectors`.

## False proofs

`tests/false-proofs/` holds AnTT projects that the checker must refuse, each in `refused/`, beside a harmless twin in
`twin/` that must pass. A twin differs from its false proof only where the refusal's reason lies, and in lacking the
refused file's `Verifies` line. A refusal must exit with status 1 and print the words in the
case's `reason` file; status 3, a limit, is no refusal. These are the kept set of known false proofs of RQ-VER-014.

| Case | What `refused/` claims | Its twin |
|---|---|---|
| `false-equation` | `claim : suc zero ≡ zero`, by `refl` | `claim : suc zero ≡ suc zero` |
| `hole` | `zero ≡ zero`, by a hole | the same, by `refl` |
| `axiom-not-allowed` | an axiom that the project file does not list | the same axiom, listed |
| `endless-recursion` | `spin (suc n) = spin (suc n)`, a call on no smaller argument, by which `ℕ → ⊥` could be had too | `spin (suc n) = spin n` |
| `negative-type` | `liar : (Liar → ⊥) → Liar`, the type to the left of an arrow in its own constructor | `liar : (⊥ → Liar) → Liar` |
| `type-in-type` | a type in `Type 0` that holds a `Type 0` | the same type in `Type 1` |
| `native-not-allowed` | native arithmetic that the project does not enable | the same, enabled |
| `native-wraparound` | `claim : 18446744073709551615 + 1 ≡ 0` in native numbers, as a wrapping 64-bit add would give | `… ≡ 18446744073709551616` |

## Requirements

| ID | How this folder meets it | Shown by |
|---|---|---|
| RQ-VER-011 | `build-antt` builds AnTT only from a checkout that `check-rattle` verified first | `tests/build-antt.sh`, `tests/check-rattle.sh` |
| RQ-VER-012 | `check-rattle` refuses another commit and every kind of local change | `tests/check-rattle.sh`, `tests/tree-hash.sh` |
| RQ-VER-013 | The image by digest, Rust by toolchain name, crates by `Cargo.lock` with `--locked`, the build with no network | `Dockerfile`, `build-antt`, and the logs of builds 4 and 5 |
| RQ-VER-014 | The false proofs above are refused, each for its own reason | `tests/false-proofs.sh` |
| RQ-VER-015 | The build fails unless every rustc command turned overflow checks on | `tests/check-overflow-checks.sh`, and the logs of builds 4 and 5 |
| RQ-VER-016 | Two clean builds of this branch's recipe, builds 4 and 5, gave the same verdicts on the same inputs | the tables below |
| RQ-VER-043 | Builds 4 and 5 gave the same bytes, on one machine | the tables below |
| RQ-VER-017 | `run-antt` runs `antt-core`, which rechecks a cache with the slow kernel | the table below; see what is not covered |
| RQ-VER-055 | `run-antt` refuses programs whose SHA-256 differ from `antt.sha256`, and `build-antt` fails on them | `tests/run-antt.sh`, `tests/build-antt.sh` |
| RQ-VER-064 | `copy-rattle` makes the copy only after `check-rattle`, from an archive of the pinned commit that hashes to the pinned tree, refuses a patch that does not apply exactly, runs `generate.sh` in the copy and writes its manifest | `tests/copy-rattle.sh`, and the copy under Measured |
| RQ-VER-065 | `run-antt` refuses a copy whose tree hash is not the one `copy.sha256` pins, or at the first line of its manifest that the inputs and the tree, as they are then, do not give | `tests/copy-rattle.sh` |
| RQ-VER-066 | `run-antt` runs a folder of this repository at its place below `/work`, and with `--mount-repository` mounts the repository below `/repo`; in both it mounts only the top-level entries that git tracks, so a project may mount another folder of it by a relative path and sees no `.git` or untracked file | `tests/run-antt.sh` |
| RQ-VER-067 | `run-antt` creates its container under a name before it starts it, and on SIGTERM, SIGINT or SIGHUP removes that container, running or not, and its copies | `tests/run-antt.sh` |

## Measured

Measured once each, on an Apple-silicon Mac; the containers ran linux/arm64, limited to 6 CPUs and 16 GiB. Time is
wall time. Memory is the container's peak anonymous memory, sampled every 0.2 s, then the kernel's `memory.peak` for
the container, which also counts page cache. A run shorter than the sampling period shows little or no anonymous
memory, so read `memory.peak` there.

### Builds

Each build started from an empty `TOOLCHAIN_OUT` and an image built with `--no-cache`; the outputs and crate cache of
the build before it had been removed. Each was run once:

- Builds 1 and 2 ran an earlier `build-antt`, which tagged every image `rattle-svm-toolchain` and did not set
  `SOURCE_DATE_EPOCH`.
- Build 3 ran a later one, which gave each image a tag of its own and set `SOURCE_DATE_EPOCH=0`.
- Builds 4 and 5 ran the recipe of this branch, which also refuses a build log without `measure`'s line and reads
  every spelling of rustc's switches. Its `check-overflow-checks` passes the logs of all five builds.

| | Build 1 | Build 2 | Build 3 | Build 4 | Build 5 |
|---|---|---|---|---|---|
| `cargo build`, wall time | 393.9 s | 426.0 s | 428.8 s | 494.8 s | 488.0 s |
| `cargo build`, peak anonymous memory | 9,416 MiB | 9,416 MiB | 9,411 MiB | 9,413 MiB | 9,412 MiB |
| `cargo build`, `memory.peak` | 9,479 MiB | 9,469 MiB | 9,469 MiB | 9,464 MiB | 9,464 MiB |
| `build-antt` in all, image and crates included | 7 min 4 s | 7 min 43 s | 7 min 58 s | 8 min 52 s | 8 min 50 s |
| rustc commands with overflow checks on | 49 of 49 | 49 of 49 | 49 of 49 | 49 of 49 | 49 of 49 |

Of the rustc commands, 48 carry `-C overflow-checks=on` and one, for `antt-appendvec`, `-C debug-assertions=on`,
under which rustc turns overflow checks on. Other jobs shared the machine during builds 2 to 5.

| Build | SHA-256 of `antt` | SHA-256 of `antt-core` |
|---|---|---|
| 1 | `8e5e07851bf89445c97e7a5b119151a360f353576b54f788a7265654ecdd8d43` | `e7cf2f2fb7fc898c6a95851aa79b81c5a9fa38d0d2bb8b503259711d2b14c1b2` |
| 2 | `0d17607e5f3379c931b5287a9c9f606ea1a3d10b7654c80b8cf463552e96fb5e` | `9ea6c410bbd6bb9c68882e8c68ad1088f618ce2ec49e15bcbda63613f0e318f7` |
| 3 | `ad77f3f0047b9633e0332b5f7e8c64e8fcbdc4e10af6d31b343cec7b082404be` | `c8ba451f90a177497c9e4273dc4c4ae39f97937841cf7485ffcceaa52f15aa17` |
| 4 | `ad77f3f0047b9633e0332b5f7e8c64e8fcbdc4e10af6d31b343cec7b082404be` | `c8ba451f90a177497c9e4273dc4c4ae39f97937841cf7485ffcceaa52f15aa17` |
| 5 | `ad77f3f0047b9633e0332b5f7e8c64e8fcbdc4e10af6d31b343cec7b082404be` | `c8ba451f90a177497c9e4273dc4c4ae39f97937841cf7485ffcceaa52f15aa17` |

Builds 3, 4 and 5, the three that set `SOURCE_DATE_EPOCH`, gave the same bytes: `cmp` finds no difference between
their programs. Builds 1 and 2 differ from each other in 24 bytes of each program, by `cmp -l`: the 20 bytes of the
build ID, and four digits of the time that mimalloc's `options.c` records with `__TIME__`. Build 3 records
`Jan  1 1970 00:00:00` there instead, so it differs from build 2 in the build ID and in those two strings, and nowhere
else.

### Verdicts and checks

The same inputs gave the same verdicts with builds 2, 3, 4 and 5: each line that a check printed for a verdict (`ok`,
`FAIL`, `passed` and the exit status) is the same for each. The table gives builds 4 and 5, of this branch's recipe. The library is AnTT's `std` at the pinned commit.
svm-antt is commit `fc87b3c18a4449878831029c212e2b9a8b0fa9a9` of `https://github.com/aeyakovenko/svm-antt`
(Apache-2.0), fetched outside this repository, with the two mounts of its `antt-project.json` changed from
`../rattle-src/rattle/antt/lib` and `../rattle-src/rattle/antt/lib/native` to `/rattle/antt/lib` and
`/rattle/antt/lib/native`; no `.antt` file was changed.

| Check | Verdict | Build 4 | Build 5 |
|---|---|---|---|
| `antt check --no-cache src` on `std`: 85 modules, 2,178 declarations | accepted | 0.5 s, 99 MiB, 141 MiB | 0.5 s, 102 MiB, 138 MiB |
| `antt check --no-cache src` on svm-antt: 9 modules, 306 declarations | accepted | 0.8 s, 116 MiB, 122 MiB | 0.7 s, 112 MiB, 120 MiB |
| `antt check src` on `std`, into an empty cache | accepted | 0.7 s, 123 MiB, 135 MiB | 0.6 s, 124 MiB, 136 MiB |
| `antt-core --kernel proved --show std.Nat.add_comm` on that cache: 6,343 items | passed | 0.1 s, 0 MiB, 27 MiB | 0.1 s, 0 MiB, 29 MiB |
| `antt check src` on svm-antt, into an empty cache | accepted | 1.0 s, 120 MiB, 138 MiB | 0.8 s, 134 MiB, 145 MiB |
| `antt-core --kernel proved --allow-native-ext nat --show svm.Serial.runB-refines` on that cache | passed | 0.1 s, 0 MiB, 30 MiB | 0.1 s, 0 MiB, 30 MiB |
| `tests/false-proofs.sh`: 8 refused, 8 twins accepted | 16 of 16 `ok` | each run at most 0.1 s, 35 MiB of `memory.peak` | the same |

A cell gives the wall time, the peak anonymous memory and `memory.peak`, as `measure` printed them. `antt-core`
printed the statement of `std.Nat.add_comm` as
`(n : "std.Nat.ℕ") → (m : "std.Nat.ℕ") → "std.Path.◌≡◌" {0} "std.Nat.ℕ" ("std.Nat.◌+◌" n m) ("std.Nat.◌+◌" m n)`,
resting on 9 other items and no axiom, and that of `svm.Serial.runB-refines` resting on 1,772 other items, 423 of
them answered by native code, and no axiom.

### The patched copy

Made once, with this branch's patch and `spec/solana/signatures/src`, by build 5; its tree hash is the line of
`copy.sha256` for linux/arm64, and the runs below used it. The copy takes 804 MiB on disk, as `du -sh` gives it. A
cell gives the wall time, then what `measure` printed, as above.

| Run | Verdict | Time and memory |
|---|---|---|
| `copy-rattle` in all, `check-rattle` included | the manifest below; the patch's project file for the library passes its check | 32 s |
| its `generate.sh`, in the container | exit 0 | 5.4 s, 3 MiB, 39 MiB |
| `check-cases spec/solana`, on the copy, the loader's facts and four broken twins among them | 10 of 10 `ok` | 91 s; each run at most 0.7 s, 199 MiB, 237 MiB |
| `run-antt spec/solana/signatures/tests antt check --no-cache src`, on the copy | 5 declarations admitted | 9 s; 0.7 s, 147 MiB, 189 MiB |
| the same, on the checkout | refused before any fact, status 2: "cannot mount /rattle/rattle/logic/solana/signatures" | 7 s |

Each call on the copy spends about 8 s on its tree hash, as each on the checkout spends about as long on
`check-rattle`'s. A project that mounted the generated logic alone, an earlier form of `spec/solana/signatures/tests`
with the four facts of `Calls.antt`, was refused on the checkout fact by fact, with status 1: there `system_call_uses
"exit"` is `[]` and `write` is a known call, as Linux's signatures give them.

```
commit 3237c1496bb7566637d2bacf51c67d8c984d4e56
patch 5929bcfb17118a1fff0a40d6f8a0df5d18ae56738ec827b06db6037d40955421 0001-generated-logic-reads-solana-signatures.patch
signatures 8c690d98ca21f57e557b165e465cdcf0732143eb32003c9b9d3d864ac08165dd
after-generate ef54a51d4fd2a1b6e84d3310fac26cc2a186dc8046f2d84a7b0c3ef19ff0cd55
```

One copy was made of these inputs. That two copies of the same inputs have one tree hash rests on ADR-0012's
experiment, which made two with an earlier header of the same patch and another library (its details, section 9).

## What is not covered

- RQ-VER-017 asks that the slow kernel recheck every published verdict. This folder gives the means, has used it on
  two theorems, and `check-vectors` uses it on the whole cache of every conformance run; nothing yet publishes other
  verdicts or checks that each was rechecked.
- The channel manifest of the Rust toolchain is trusted as static.rust-lang.org serves it, over HTTPS.
- All five builds ran on the same machine, for linux/arm64. A build on another machine, or on x86-64 Linux, where
  AnTT is mainly tested, has not been tried.
- The base image is trusted as Docker Hub serves it under its digest; it was not rebuilt from its sources. The
  programs run in it, so its C library and loader are trusted as well.
- AnTT's own trusted base, which its README lists (the fast kernel, the cache, native extensions, `libc`,
  `num-bigint`, `mimalloc` and the Rust toolchain), is trusted here as well.
- A checkout can change between `check-rattle` and the end of a build or a run; the container mounts it read only,
  but the host can still write to it. So can a copy, after `run-antt` has checked its manifest.
- `copy.sha256` holds the tree hash of a copy that `copy-rattle` made on one machine, once. That another machine makes
  the same tree is not known, and a copy made with a `generate.sh` that went wrong there would be pinned as it is.
- The manifest names the inputs as they are on disk, committed or not; a verdict of record also needs them committed.
- `generate.sh` and what it writes are trusted, as ADR-0004 says: nothing checks them, and the tree hash only records
  them.
- The patches' BUILD edits are read, not built: no Bazel and no Rattle compiler runs here. No check of ours reads what
  a patch changes, beyond `check-comments` reading its header and `copy-rattle` the project file that it gives a
  library of `spec/solana`.
