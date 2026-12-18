# ADR-0003: `verify/` shares no code with the code it judges

Status: Accepted

## Context

`verify/` runs built programs on given accounts and prints what they did (RQ-VER-018), compares the output of the
two backends (ADR-0002), and holds our model of Solana against what real validators do (RQ-VER-023). Its verdicts
stand guard over HZ-1, compiled code that does something its source does not, and HZ-2, a guarantee true of our
model and false of Solana.

A test that reuses the code under test proves nothing. If the encoder and the decoder read the same instruction
table, a wrong entry is written and read back the same wrong way, and every comparison passes. Two copies of one
piece of logic are a defect anywhere except across such a trust boundary, where they are the point.

Solana publishes its own VM as a crate, `solana-sbpf`, licensed Apache-2.0. It holds an interpreter, a just-in-time
compiler for x86-64, an assembler, a disassembler and a verifier (`anza-xyz/sbpf`, `Cargo.toml` and `README.md`).

## Options

### Share our tables and types with `verify/`

One instruction table and one set of trace types, read by the compiler and by `verify/` alike. Cost: the least code,
and one fact in one place. Risk: a fault in a shared part is invisible to every test that uses it. Rules out
`verify/` as an independent judge.

### `verify/` imports nothing of ours

`verify/` reads only built files and recorded data, and decodes and runs programs with Solana's own crates. Where it
must read what our code writes, such as a trace, both sides follow a written seam and share no code. Cost: each
format is written twice, once on each side of its seam. Risk: a fault in Solana's crate is believed, so the crate
joins the trusted base. Rules out reusing our Rust helpers in `verify/`.

### `verify/` decodes with a second decoder of our own

Write an independent decoder and VM inside `verify/`. Cost: a second implementation of sBPF to write and test, with
nobody else's use to find its faults. Rules out nothing, but spends the most effort for the least independence.

## Decision

`verify/` is to import nothing of ours. Its row in the dependency table shall name no folder of ours to import, and
`check-layers` is to refuse a Rust package that breaks this (RQ-VER-003). It is to decode instructions only with
Solana's VM crate (RQ-VER-022). `tools/` is held to the same rule, for the same reason: a check shares no code with
what it checks.

## What it makes harder

- Every format that crosses into `verify/`, such as the trace of seam S5, has two implementations that must agree.
  The seam's document and its examples are the only link between them.
- Solana's VM crate joins the trusted base, at the version that `verify/` pins in its lock file.
- A helper that both sides would like to share is written twice, on purpose, and each copy says so in one line.

## What would change our mind

- Solana's VM crate disagrees with real validators on the conformance vectors. The vectors then become the judge,
  and the crate a second opinion.
- The crate's licence changes, or it stops being maintained.
- Keeping a format in step from two sides fails in practice. Both sides could then be generated from the seam's
  document, still with no hand-written code in common.

## Sources

- `anza-xyz/sbpf` at `f2645a677fbdf16f7e9724a9e3518a85e1678da9`: `Cargo.toml` (name, licence), `README.md`
  (Description).
