# ADR-0007: Read the vectors' Protobuf with a decoder of our own, not a Protobuf crate

Status: Accepted

## Context

The serialization vectors are Protobuf messages of protosol v19.0.0's schema (`docs/vectors.md`). The reader must
read each one, or refuse it with a stated reason (RQ-VER-025), so that what our model is checked against is what
the validators recorded (RQ-VER-023, HZ-2). A vector that does not match the pinned schema, such as one with a field
the schema does not define, means the vectors and the schema disagree, and must be refused rather than read in
part. The reader needs 9 messages of `vm_serialization.proto`, `instr.proto`, `context.proto` and
`metadata.proto`, which use only varints, `fixed64`, bytes, strings and nested messages. A new dependency needs a
record of what it does, who maintains it, its licence, its size, and what we would do without it.

## Options

### `prost` 0.14.6 with hand-written message types

`prost` decodes Protobuf into Rust types that `#[derive(prost::Message)]` describes. Maintained by the tokio-rs
project (`github.com/tokio-rs/prost`), licence Apache-2.0, needs Rust 1.85. Crates of 34,593 bytes (`prost`) and
21,683 bytes (`prost-derive`). It adds three packages to `verify/Cargo.lock`, `prost`, `prost-derive` and `anyhow`;
`bytes`, `itertools`, `proc-macro2`, `quote` and `syn` are already there. Cost: about 120 lines of types that
restate the schema, and checks of our own after decoding. Risk: as the Protobuf format asks of a decoder, it skips
unknown fields, lets a repeated singular field overwrite the first, and reads any nonzero bool as true, so a vector
that disagrees with the schema is read without a word. Seeing those cases would need a second pass over the bytes.

### `prost` with `prost-build`

The same, with the types generated from the `.proto` files by a build script. It needs `protoc` on every machine
that builds `verify/`, or a bundled one, and reads protosol from outside the repository at build time. The
generated code is not in the repository to review. It has the same silence about unknown fields.

### A decoder of our own

A reader of the wire format, about 120 lines with tests, and one function per message, about 300 lines. No new
package. Every refusal names the message, the field and the byte where it starts. It refuses fields the schema
does not define, a singular field given twice, a bool other than 0 or 1, a `uint32` out of range, an address that
is not 32 bytes, and groups, which the schema never uses. Cost: about 420 lines to keep, and a change to the pinned
schema means a change here. Risk: our reading of the format could be wrong; the tests encode each wire type and
each refusal, and the reader reads all 1,000 pinned vectors.

## Decision

The decoder of our own, in `verify/vectors/src/wire.rs` and `verify/vectors/src/decode.rs`. It is the only option
that refuses, with a reason, a vector that does not match the pinned schema, which is what RQ-VER-025 asks; it
adds no package, and it needs no build script and no `protoc`.

## What it makes harder

- A new version of protosol, or a new harness, needs its messages written by hand. Each is about 30 lines.
- The decoder is ours to test; a fault in it would be ours to find.

## What would change our mind

- Needing more than a few more messages, such as the `instr` or `syscall` harnesses with their larger schemas.
- A Protobuf crate that reports unknown fields and repeated singular fields, with the licence and size above.

## Sources

- protosol `6b7c57d4dda4f0f54a1309878d8224df06e1ebab` (tag `v19.0.0`): `proto/vm_serialization.proto`,
  `proto/instr.proto`, `proto/context.proto`, `proto/metadata.proto`, `LICENSE`.
- The Protobuf encoding guide, `protobuf.dev/programming-guides/encoding/`: wire types, varints, packed fields,
  and "last one wins" for a repeated singular field.
- The crates.io registry API for `prost`, `prost-derive` and `prost-build` 0.14.6: versions, licences, sizes,
  repositories, Rust versions and dependencies.
- `verify/Cargo.lock` at the commit before this record, for the packages already present.
