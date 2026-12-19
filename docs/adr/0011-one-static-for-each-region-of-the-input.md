# ADR-0011: The loader gives the input as one static for each region that Agave maps

Status: Accepted; ADR-0014 supersedes its read-only data of accounts passed writable

## Context

Rattle gives a static no address. Each run picks a `Placement`, and a guarantee holds for every placement that
`allocate` admits: not at 0, aligned to the static's type, below 2^64, clear of other blocks; a block has one
`writable` flag and a static no holes (details, section 1). With both address-space features on, as in every vector,
Agave maps the input as regions: buffer pieces, writable; each account's data, writable only if it can be changed; and
in the aligned layout 10,240 unmapped bytes after each account's data (section 2). All 1,000 serialization vectors
record more than one region and a read-only one; 674 unmapped space between regions, 97 a region of no bytes.

ADR-0005 gives the input as one writable static, sent and filled whole by `invoke` and `finish`, beside a layout of
offsets into it (its details, sections 1 and 6). That static is never read-only where Agave is (RQ-PLAT-004), its one
region is no vector's (`regions`, ADR-0010, RQ-PLAT-023), and a program may write data there that faults in Agave
(HZ-2). Agave's placement must be one Rattle admits, or no guarantee reaches the run (HZ-3).

## Options

### One static for each region

Cost: statics, placement and proof, a layout of pointers, `invoke` and `finish` on a list: about 200 lines, estimated.
Proof: Rattle's kept, rows T0 as before. Risk: HZ-3, met by a proof. Rules out offsets between regions, and growth.

### One static for the whole input, as ADR-0005 has it

What the VM shows from 2^34 on, unmapped space as zeros. Cost: none to the rows. Risk: HZ-2, as a program may read
unmapped space and write read-only data where Agave faults. Rules out RQ-PLAT-004 and `regions` on every vector.

### One static for each region, with room to grow

As the first, with 10,240 zero bytes after the data of each account that can be changed. Cost: as the first. Risk:
looser than Agave, which faults on a load there before a store grows the data, and limits growth per transaction.

## Decision

One static for each region: read-only where Agave maps data so, and checked region by region against the vectors.

- **Statics**, in order: each buffer region, writable; each account's data at its original size, writable if Agave's
  `can_data_be_changed` holds; nothing for unmapped space; an empty static for an empty region; none for a repeat.
- **Types.** Rattle may place a static wherever its type's alignment allows, and rounds an aligned type's size up to
  its alignment. So in the aligned layout each buffer region is split at its first and last multiples of 8: the
  64-bit words between are aligned to 8, the zero to seven bytes outside to 1. An account's data stays one static,
  aligned to 8 if its size is a multiple of 8 and to 1 if not. The old layout pads nothing, so all its statics to 1.
- **The layout**, read-only, built by the backend at entry, the loader's one export: a pointer and a size for each
  static of the input, then for each position pointers to its entry, key, owner, lamports, size and data, and its
  data's original size; a repeat copies its first. Pointers, since the two layouts put these fields at other offsets.
- **Rows and library.** `invoke` and `finish` read the list through `row.list`, as Linux's `readv` reads its buffers.
  `invoke` sends the metas, instruction data, seeds, layout and every static of the input, and fills every static of
  the input; `finish` sends every static of the input. The library reaches the input only through the layout.
- **No room to grow.** A store past an account's data is undefined: safe, as a stricter model makes proofs harder.
- **The placement.** Beside the loader, `spec/solana` states `placed_at : Input → List (StaticId × ℕ)` and
  `PlacesAsSolana : Input → Placement solana → Type 0`, and proves (T2) that for every input `may_give` allows,
  `allocate` admits each static at its place. ADR-0010's `regions` and `addresses` compare `placed_at` with a vector;
  the layout's address is the backend's, not Solana's.

## What it makes harder

- ADR-0005's rows: `invoke` reads the list and judges each static; `finish` needs a row of its own, not Bare's
  `silent_report`; the routine (S4) must abort on a layout that is not the loader's.
- The library cannot walk the input by offsets from `r1`, as Solana's own entrypoint does.
- The backend builds the layout at entry, paying compute units for each position, in room no MIR object uses: 26,568
  bytes at 255 accounts, beside the routine's 22,752, where Agave's smallest heap is 32 KiB.
- A program that reallocates can't be proved yet. A callee that grows an account leaves bytes past the static that
  the finish event does not carry (RQ-PLAT-010), and the row must still allow that reply (RQ-PLAT-013).
- For `regions`, the loader's interface joins the statics that tile each region, as the case format leaves to it.

## What would change our mind

- A program that must reallocate: the third option, with its looseness listed.
- No room for the layout and the routine: it keeps entry and data pointers, and the rows the aligned layout's offsets.
- A vector whose regions the placement does not give; a Rattle static with holes or its own writability by range.

## Sources

Rattle at `3237c1496bb7566637d2bacf51c67d8c984d4e56`; Agave at `v4.5.0`, `889c59a6add6f8f9ee10aa604d8efd93cd788353`;
sbpf at `v0.27.0`, `da5dbc0f016706258c47099faabb92dd10b89c85`; `solana-program-entrypoint` 3.1.1 from Agave's
`Cargo.lock`; the vectors at `verify/vectors/pins`. Files, lines and commands:
[details](0011-one-static-for-each-region-of-the-input-details.md).
