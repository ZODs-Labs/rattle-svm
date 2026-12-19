# ADR-0018: rattle-svm is measured against Rust and Lean on one pinned runtime, by written specs, cost and assurance apart

Status: Accepted, by the owner

## Context

The README's roadmap promises "compute units measured against Rust". A validator charges a program by compute units,
which are deterministic, and by the rent on its bytes; sBPF's frames, call depth and heap bound it
(`spec/solana/README.md`; RQ-COMP-009). Two comparisons exist. `solana-program-rosetta` (Apache-2.0) gives five
programs in Rust, Zig, C and assembly with compute-unit tables, but no written spec, no refusal paths, no Lean and no
stated runtime. `aeyakovenko/lean-svm` (Apache-2.0, at `bf70fd851ac6af9413146d3ec0c1c232a9a2b004`) compiles Lean to
sBPF and tables its programs against `no_std` Rust that its authors wrote, on LiteSVM 0.18.2: its counter costs 45, 50
and 52 compute units against Rust's 27, 32 and 37, in a smaller `.so`. Neither checks that two entries do the same
thing, so one can look cheaper by checking less. Our runner (`verify/litesvm-runner`) records the compute units of
every run (seam S5), on Agave 4.3.2's program runtime, while our vectors pin Agave v4.5.0. rattle-svm has no compiler
yet. HZ-6: a published number that says more than it measured.

## Options

### Join solana-program-rosetta
Cost: Rattle entries upstream, once they exist. Proof: no assurance is compared. Risk: no spec or equivalence check,
and no refusal paths. Rules out Lean entrants, DeFi workloads and a pinned runtime that we control.

### Reproduce lean-svm's tables
Cost: low. Risk: the Rust baselines and the numbers are its authors', and one Lean tool stands for Lean. Rules out an
independent result.

### Our own suite, on rosetta's and lean-svm's programs
Cost: a harness in `verify/bench/` of about 600 lines of Rust (T0 estimate), a written spec and case files for each
program, a build recipe for each entrant's toolchain, and CI. Proof: an equivalence gate before any number counts.
Risk: building Lean toolchains in our container, and disputes over entries. Rules out nothing; rattle-svm joins later.

### Wait until rattle-svm compiles
Cost: none now. Rules out early targets for our backend, and the baseline the roadmap item needs.

## Decision

Our own suite ([details](0018-measure-against-rust-and-lean-by-written-specs-details.md)):

- **Programs, in four groups:** micro (noop, log, compare two keys), core (counter, lamport transfer, vault), CPI
  (create an account at a program-derived address, an SPL token transfer) and DeFi (a constant-product swap, rosetta's
  token subset). Each has a written spec: accounts, instruction, checks, effects, and the error of each refusal.
- **A gate:** an entry counts only if it passes every case of its program's spec, success and each refusal, with the
  same account effects and error class. An entry that fails is reported as failing, never measured.
- **One runtime:** Agave's program runtime at the release our vectors pin, sBPF v3, that release's mainnet features.
  Our runner moves to that release first. Mollusk's bencher must agree exactly on one program of each group.
- **Two tables, never ranked against each other.** Cost: compute units on each path, the program's own share of them,
  `.so` and `.text` bytes, peak stack frames and heap. Assurance: what is proved, at what level, what is trusted,
  proof and build time, and lines of spec and of proof.
- **Entrants:** Anchor, Pinocchio and `no_std` Rust; Zig and assembly from rosetta as a floor; lean-svm and the Lean
  Solana Kit; rattle-svm when its backend writes a `.so`. Each is fetched at a pinned commit outside the repository,
  built in the toolchain's container and never vendored. Entries are their authors' own, and the authors are invited
  to submit better ones.
- **Reports:** a JSON record of each run and a generated table, each number with its entrant's commit, toolchain and
  runtime. The README quotes a number only through `docs/assurance/CLAIMS.md`.

## What it makes harder

- Each Lean toolchain pins its own Lean, and builds slowly; this machine runs only `linux/arm64` containers.
- Our runner must move from Agave 4.3.2 to the pinned release before the first published number.
- Entrants change: every pin is refreshed by hand, and a table names the commits it measured.
- Entrants encode instructions differently (Anchor's discriminators). The spec states the instruction; the harness
  gives each entrant an encoder, and the gate compares effects, not instruction bytes.

## What would change our mind

- rosetta or an Anza benchmark gaining written specs with an equivalence gate, Lean entrants and a pinned runtime:
  our entries would go there instead.
- An entrant's licence that forbids running it or publishing its numbers: it would be left out and said so.
- Mollusk and our runner disagreeing on a program's compute units: each would be reported until the cause is found.

## Sources

`README.md` (Roadmap, Where it stands); seam S5; `spec/solana/README.md`; `verify/Cargo.lock` (LiteSVM 0.18.4,
`solana-program-runtime` 4.3.2); `docs/vectors.md` (Agave v4.5.0); the entrants and their numbers in the
[details](0018-measure-against-rust-and-lean-by-written-specs-details.md).
