# The benchmark

`verify/bench` measures other authors' Solana programs on one runtime, after a gate, as ADR-0018 decides. rattle-svm
has no entries yet: it joins when its backend writes a `.so`.

**No number it prints is publishable yet.** ADR-0018 measures on Agave's program runtime at the release that
`verify/vectors/pins` follows, v4.5.0. The runner runs Agave 4.3.2's, inside LiteSVM 0.18.4, and moves when a release
of LiteSVM runs v4.5.0. Every number in a record and a table names the runtime it ran on, so a number from 4.3.2
cannot pass for one from v4.5.0. A number reaches the README only through a row of `docs/assurance/CLAIMS.md`.

## What it does

1. `verify/bench/fetch` fetches each entrant at the commit and tree hash that `verify/bench/pins` gives.
2. `verify/bench/build <entrant>` builds an entrant's programs in a container pinned by digest, from toolchain
   archives pinned by SHA-256, and writes each as `built/<entrant>/<program>.so`. Beside them it writes a
   `manifest`: the entrant, the commit and tree hash it built, the toolchain, and each `.so`'s SHA-256. `bench` and
   `cross-check` refuse a build whose manifest names other code than the pins, or a `.so` it does not list.
3. `bench` runs every benchmark case of each program's spec (`verify/bench/specs/`) on the runner, with the
   entrant's encoding of the instruction. It refuses to run while the specs hold a file that differs from the
   commit, so the suite's commit is the whole suite. An entry that ends any benchmark case otherwise than the case
   says is listed as failing, with each case it missed, and has no number. An entry that passes them all is
   measured.
4. `cross-check` runs the first benchmark case of one measured entry of each group in Mollusk's bencher, and
   compares its compute units with the runner's.

## How to run it

From the repository root, with `RATTLE_SVM_BENCH` naming a folder outside every repository:

```
verify/bench/fetch
verify/bench/build lean-svm-rust          # and rosetta-rust, rosetta-pinocchio, lean-svm-lean
cd verify
cargo run --locked -p bench -- "$RATTLE_SVM_BENCH/built" "$RATTLE_SVM_BENCH/runs/<new folder>"
cargo run --locked -p cross-check -- "$RATTLE_SVM_BENCH/runs/<that folder>/record.json" "$RATTLE_SVM_BENCH/built"
```

A build keeps what it made in a Docker volume for its platform, `rattle-svm-bench-arm64` or
`rattle-svm-bench-amd64`, so a build stopped by its deadline goes on from there when run again; Lean's build of
lean-svm takes several such runs. `docker volume rm` removes them.

## The entrants

Each entrant is built with the toolchain its own repository pins, as ADR-0018 decides.

| Entrant | Programs | Code | Toolchain, as the entrant pins it | Container |
|---|---|---|---|---|
| `rosetta-rust` | log, compare keys, transfer lamports | `joncinque/solana-program-rosetta`, Apache-2.0 | Agave's CLI 3.1.5 (`install-solana.sh`) and its `cargo-build-sbf`, which installs platform-tools v1.52 | `linux/amd64` |
| `rosetta-pinocchio` | transfer lamports | the same | the same | `linux/amd64` |
| `lean-svm-rust` | noop, counter | `aeyakovenko/lean-svm`'s `no_std` baselines, Apache-2.0 | platform-tools v1.58 and the `rustc` flags of `scripts/build-and-test.sh` | `linux/arm64` |
| `lean-svm-lean` | noop, counter | `aeyakovenko/lean-svm`'s `Noop` and `Counter`, Apache-2.0 | Lean v4.36.0 (`lean-toolchain`) and lean-svm's own compiler | `linux/arm64` |

These toolchains emit sBPF v0 for the Rust entrants and sBPF v3 for Lean, as each ELF's `e_flags` says; the runner
runs both under its mainnet feature list. lean-svm is fetched at the commit ADR-0018 names, and its
`lake-manifest.json` is checked against a SHA-256 before Lake fetches the dependencies it pins. Agave publishes its
CLI 3.1.5 for `x86_64` Linux only, so rosetta builds in an `x86_64` container, which this machine runs under
emulation. Its tarball is the one Agave's installer
fetches, `solana-release-x86_64-unknown-linux-gnu.tar.bz2`, downloaded from the release page and checked by its
SHA-256. platform-tools v1.58 and Lean v4.36.0 publish `linux/arm64` builds. The container is Rust's image
`rust:1.100.1-trixie`, pinned by digest. A program an entrant has no entry for is left empty, never written by us.

## What it measures

For each benchmark case of each measured entry: the compute units the runtime reports, the encoded instruction data,
and how the run ended: a success, a refusal by the program itself (its exit code, a panic or an abort), a refusal by
the runtime (a check of what the program did), or a VM fault. A VM fault makes the runtime charge every unit left, so
a run whose units equal its limit is marked "meter emptied by a VM fault" and shows no cost. For the entry: the
`.so`'s bytes and SHA-256, the bytes of its `.text` section, its sBPF version, and how many of its refusals its
program made itself. Each benchmark case runs
once, since compute units are deterministic. A record is one line of JSON in the trace format's written form
(`record.json`), and `table.md` is generated from it. Each names the suite's commit, and each entry its source's
commit and tree hash and its toolchain.

## The cross-check

`verify/bench/mollusk` holds the `cross-check` command. It depends on Mollusk 0.16.4 and its bencher, the last
releases on Agave's 4.3 line. They are locked in `verify/Cargo.lock`, which resolves them to the same Agave 4.3.2
crates and `solana-sbpf` 0.23.0 that LiteSVM runs, and the command gives Mollusk the runner's mainnet feature list
and compute budget, with each benchmark case's compute unit limit. The two harnesses therefore run one runtime, and
their compute units must be equal. It runs again when the runner
moves.

## What it does not measure yet

- The program's own compute units, less those of the programs it calls and of each system call's fixed charge: the
  runner reports only the instruction's total.
- Peak stack frames and peak heap: the runner keeps no trace of the VM's frames or the program's allocations.
- Return data: the trace format does not record it, so a spec's "no return data" is not checked.
- The assurance table of ADR-0018: what each entrant proves, at what level, and what it trusts.
- Wall-clock time, which depends on the validator and the machine, not on the program.

## Error classes

A refusal is compared by its class, not its number (`verify/bench/specs/README.md`). Runtime errors that mean one
class in any program are listed in `verify/bench/src/class.rs`; an entrant's own errors, with the line of its source
that gives each, in `verify/bench/src/entrant.rs`.
