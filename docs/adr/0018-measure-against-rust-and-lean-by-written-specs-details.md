# ADR-0018, details: the benchmark

## 1. The programs

| Group | Program | What it does | Taken from |
|---|---|---|---|
| Micro | Noop | Returns success, reading nothing | lean-svm's `Noop` |
| Micro | Log | Logs a fixed string with `sol_log_` | rosetta's `helloworld` |
| Micro | Compare keys | Compares an account's key with its owner's key | rosetta's `pubkey` |
| Core | Counter | Adds one to a 64-bit count in an account the program owns, after checking that it is passed, writable, owned by the program and large enough, and that the count does not overflow | lean-svm's `Counter`; our milestone 1 counter (RQ-PLAT-014) |
| Core | Transfer lamports | Moves an amount, a little-endian 64-bit integer, between two accounts | rosetta's `transfer-lamports` |
| Core | Vault | Deposits and withdraws with owner, alias and signer checks | lean-svm's `Vault` |
| CPI | Create at a derived address | Creates an account at a program-derived address through the system program | rosetta's `cpi` |
| CPI | Token transfer | Transfers SPL tokens through the token program | lean-svm's `DutchAuction` and `Amm` paths |
| DeFi | Constant-product swap | Swaps with 128-bit arithmetic and keeps `x * y >= k` | lean-svm's `Amm` |
| DeFi | Token subset | Initialize mint and account, mint, transfer, burn, close | rosetta's `token` |

The suite grows only by ADR, so a result names the suite it ran.

## 2. A written spec

Each program has a spec in `verify/bench/specs/<program>.md` and its cases in `verify/bench/specs/<program>/`, our
own data:

- **Accounts:** each account's role, whether it signs, whether it is writable, its owner and its data layout.
- **Instruction:** its fields and their meaning, independent of any entrant's encoding.
- **Checks:** every condition the program refuses, each with its error class: wrong owner, missing signer, read-only,
  too small, overflow, insufficient funds, or a refusal from a called program.
- **Effects:** for a success, every byte of every account afterwards, the logs and the return data.
- **Cases:** a success for each instruction, and one case for each check, each with its expected effects or error.

An entrant gets an encoder in the harness that turns a case's instruction into its own bytes, as Anchor's 8-byte
discriminator requires. The gate compares effects and error classes, never instruction bytes or error numbers, since
entrants number their errors differently.

## 3. The gate

An entry counts for a program only if, on the pinned runtime, it gives every case of that program's spec its
expected effects or error class. An entry that fails any case is listed as failing, with the case, and has no number.
This is what makes one entry's lower count a property of its code, not of a check it skipped.

## 4. The runtime

- Agave's program runtime at the release that `verify/vectors/pins` follows (v4.5.0 today), through our runner, with
  sBPF v3 and that release's mainnet feature set. Our runner runs Agave 4.3.2's today (LiteSVM 0.18.4), so it moves
  to the pinned release before the first published number. An entrant built with its authors' pinned toolchain may
  emit an older sBPF version, as rosetta's and lean-svm's Rust entries emit v0; the record names each ELF's version
  (RQ-VER-071).
- A cross-check: Mollusk's bencher, at the version that follows the same release, runs one program of each group. Its
  compute units must equal ours. A difference is reported, and the cause found, before anything is published.
- Compute units are deterministic, so each case runs once. Wall-clock time, JIT speed and the fee market are not
  measured: they depend on the validator and the machine, not on the program.

## 5. What is measured

**Cost**, for each program, each entrant that passes the gate, and each case:

| Measure | How |
|---|---|
| Compute units | What the runtime reports for the instruction (seam S5's `compute` event) |
| The program's own compute units | Compute units less those of the programs it calls and of each system call's fixed charge, as rosetta reports them |
| `.so` and `.text` bytes | From the ELF that the entrant's build writes |
| Peak stack frames and heap | From the runtime's trace of the run, for the deepest case |

**Assurance**, for each entrant, once:

| Measure | Meaning |
|---|---|
| What is proved | The properties stated, in the entrant's words, with their source |
| At what level | Source, translation-validated or bytecode |
| What is trusted | The compiler, the model of Solana, the checker, anything else |
| Proof and build time | One clean run of each, on the same machine |
| Lines | Of spec and of proof, as the entrant's repository counts them |

The two tables are never combined into one score.

## 6. The entrants

| Language | Entrant | Source, licence | Builds sBPF with |
|---|---|---|---|
| Rust | Anchor | `solana-foundation/anchor`, Apache-2.0 | Solana's platform-tools |
| Rust | Pinocchio | `anza-xyz/pinocchio`, Apache-2.0 | Solana's platform-tools |
| Rust | `no_std` Rust | rosetta's and lean-svm's Rust baselines, Apache-2.0 | Solana's platform-tools |
| Floor | Zig, assembly | rosetta, Apache-2.0 | Their own toolchains |
| Lean | lean-svm | `aeyakovenko/lean-svm`, Apache-2.0 | Its own Lean-to-sBPF compiler |
| Lean | Lean Solana Kit | `MidTermDev/lean-solana-kit`, Apache-2.0 | Its `lsk` command |
| Rattle | rattle-svm | This repository | Its backend, when there is one |

Each entrant is fetched by a pinned commit and a hash, as `verify/vectors/fetch` fetches the vectors, into a folder
outside the repository, and built in a container from the toolchain it pins. Where a program has no entry from an
entrant's authors, the table leaves the cell empty rather than writing one ourselves; the authors are invited to add
it. Asymmetric Research's lean-svm (AGPL-3.0) and QEDGen's qedsvm are models and checkers of programs, not compilers
of them, so they are not entrants; nor is a JIT such as lean-svm-jit, which changes how fast a validator runs a
program and not what it costs.

## 7. Reports

Each run writes a JSON record with, for each number, the entrant's commit and hash, the toolchain's version, the
runtime's release and the suite's commit, and a generated table from it. A published table names the run it came
from. The README quotes a number only through a row of `docs/assurance/CLAIMS.md` that points to that run. Once
rattle-svm has entries, CI fails when one of them costs more compute units than its last recorded run.

## 8. Requirements

Added at acceptance as RQ-VER-068 to RQ-VER-070:

- RQ-VER-068: the benchmark measures an entry only if it passes every case of its program's spec on the pinned runtime.
- RQ-VER-069: every entrant is fetched at a pinned commit and hash and built in a pinned container, and every published
  number names them and the runtime's release.
- RQ-VER-070: Mollusk's bencher and our runner give the same compute units on one program of each group.

## 9. What the published comparisons say today

These are the figures that the ADR rests on, as their authors report them. None is reproduced by us yet.

- rosetta (README, `main`): `transfer-lamports` costs 459 compute units in Rust, 37 in Zig, 104 in C, 30 in assembly
  and 27 in Rust with Pinocchio; `cpi` costs 3,698 in Rust, 2,967 in Zig, 3,122 in C and 2,771 with Pinocchio.
- lean-svm (`README.md` at `bf70fd851ac6af9413146d3ec0c1c232a9a2b004`, LiteSVM 0.18.2, platform-tools v1.58): the
  counter's three instructions cost 45, 50 and 52 compute units in Lean and 27, 32 and 37 in its `no_std` Rust, with a
  `.so` of 1,256 bytes against 1,696; the vault costs 195 against 177.
- The Lean Solana Kit compiles Lean to sBPF and proves its programs at the bytecode level; it reports proof times, not
  compute units.

## 10. Sources

- `joncinque/solana-program-rosetta`, README: <https://github.com/joncinque/solana-program-rosetta>
- `aeyakovenko/lean-svm` at `bf70fd851ac6af9413146d3ec0c1c232a9a2b004`, `README.md` and `benchmarks/`:
  <https://github.com/aeyakovenko/lean-svm>
- Pinocchio: <https://github.com/anza-xyz/pinocchio>
- Mollusk's bencher: <https://docs.rs/mollusk-svm-bencher>
- The Lean Solana Kit: <https://github.com/MidTermDev/lean-solana-kit>
- Asymmetric Research's lean-svm, QEDGen's qedsvm and lean-svm-jit, as models, checkers and a JIT:
  <https://github.com/QEDGen/qedsvm>, <https://github.com/aeyakovenko/lean-svm-jit>
