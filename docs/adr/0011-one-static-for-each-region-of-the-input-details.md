# ADR-0011 details: the input as one static for each region

Worked material for [ADR-0011](0011-one-static-for-each-region-of-the-input.md). Everything here was read, not built:
tier T0. The counts were taken from the vectors with the commands at the end, and copy none of their data.

## Pins

| What | Pin |
|---|---|
| Rattle | `3237c1496bb7566637d2bacf51c67d8c984d4e56`; paths below start at its `rattle/` folder |
| Agave | tag `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`; every Agave path and line below is at it |
| sbpf | `anza-xyz/sbpf` at tag `v0.27.0`, commit `da5dbc0f016706258c47099faabb92dd10b89c85`, the version Agave pins |
| Entrypoint | `solana-program-entrypoint` 3.1.1 from crates.io, the version Agave's `Cargo.lock` pins |
| Vectors | `verify/vectors/pins`, decoded with libprotoc 37.0, as `docs/vectors.md` does |

## 1. What Rattle gives a static

- A static is an id, terms, a type, a first value and one `writable` flag, and no address
  (`logic/semantics/language/src/Syntax.antt`, lines 376 to 381). A run's `Placement` gives each one its address
  (`logic/semantics/machine/src/Statics.antt`, lines 30 to 35), and `Starts` lets the run pick any placement
  (`logic/semantics/machine/src/Machine.antt`, lines 180 to 184).
- A guarantee holds for every run: `IsCorrect.always` and `ends_well` take every trace and ending
  (`logic/guarantees/src/Guarantee.antt`, lines 116 to 125). So a proved program is right at every placement that
  `allocate` admits: not at 0, at a multiple of the static's alignment, below 2^64, clear of every live block
  (`logic/semantics/memory/src/Memory.antt`, lines 82 to 91). Nothing in `IsVerified` asks that Agave's placement be
  one of them: `StartsWith` asks only that some placement starts (`logic/guarantees/src/Verified.antt`, lines 37 to
  40). If Agave's were not admitted, no Rattle run would match the real one, and a guarantee would say nothing of it.
- A static's block is one range, of its type's size, with one `writable` flag (`Statics.antt`, lines 85 to 89;
  `Memory.antt`, lines 43 to 50). A block gets holes only when pages of a mapping are unmapped (`Memory.antt`, line
  142). An aligned type's size is rounded up to its alignment
  (`third_party/rust/logic/semantics/language/src/Layout/Rules.antt`, line 112).
- A pointer reaches only the block its provenance names, even where another block has the address (`Memory.antt`,
  lines 3 to 4 and 98 to 104). A row's footprint is lists of buffers, each a pointer and a size
  (`logic/semantics/denotation/src/Platform.antt`, lines 46 to 60), and the machine sends and fills them one by one,
  each within its own block (`logic/semantics/machine/src/World.antt`, lines 192 to 223). Linux's `readv` and `writev`
  read their list of buffers, pointers with provenance included, through `row.list`
  (`logic/linux/calls/src/Vectored.antt`, lines 26 to 40 and 98).

## 2. What Agave maps

With `virtual_address_space_adjustments` and `account_data_direct_mapping` on, as in all 1,000 vectors
(`docs/vectors.md`, Counts), `write_account` closes the buffer's region before each account's data, maps the data as a
region of its own, and moves the next region's address past it (`program-runtime/src/serialization.rs`, lines 146 to
208); `finish` closes the last region (lines 219 to 223).

- **Buffer regions** are always writable: `push_region` maps a `*mut` slice (lines 210 to 217), which sbpf maps
  writable (`src/memory_region.rs`, lines 85 to 109).
- **Data regions** are writable if the account can be changed and its data is not shared, and read-only otherwise
  (lines 56 to 69). Changed means writable and owned by the program
  (`transaction-context/src/instruction_accounts.rs`, lines 337 to 356). A shared account's data that can be changed
  is mapped read-only, and its first store unshares it and maps it writable (`transaction-context/src/transaction.rs`,
  lines 678 to 790). The model follows `can_data_be_changed` alone, as the program sees it; at the pin the vector
  reader's rule, the same, agrees with all 1,000 vectors (`docs/vectors.md`).
- **The aligned layout** reserves 10,240 bytes after each account's data that no region maps (lines 170 to 186), so
  the next region starts at an address `d mod 8` past a multiple of 8, after `d` bytes of data. Up to 8 bytes of the
  buffer are mapped nowhere (lines 196 to 204). A load there faults; a store into the room of an account that can be
  changed grows its data, and any other store faults (`transaction.rs`, lines 690 to 746; `program-runtime/src/vm.rs`,
  lines 395 to 476). An account with no data still has a data region, of no bytes.
- **The old layout**, for programs that the deprecated loader owns, pads nothing and reserves nothing (lines 356 to
  447), so after the first region no field lies at a known alignment. An account with no data has no data region.

## 3. The statics

For each input the loader gives, in the VM's order, the statics that tile each region:

| Region | Statics | Writable | Aligned to |
|---|---|---|---|
| Aligned layout, a buffer region | the bytes before its first multiple of 8, if any; the 64-bit words up to its last multiple of 8; the bytes after it, if any | yes | 1; 8; 1 |
| Aligned layout, an account's data | one, at its size when the instruction began | if `can_data_be_changed` | 8 if its size is a multiple of 8, else 1 |
| Old layout, any region | one | as above | 1 |

In the aligned layout only a region that follows data of a size not a multiple of 8 has bytes before its words, and
only the last region can have bytes after them, when the instruction data's size is not a multiple of 8 and no account
pointers follow. Each static's id comes from a range that no crate uses, as Linux's do
(`logic/linux/inputs/src/Inputs.antt`, lines 38 to 47); a crate that defines one anyway faults as it loads
(`logic/guarantees/src/Typed.antt`, lines 148 to 150). A repeated position adds no static.

The first hand-checked vector of `docs/vectors.md`, in the aligned layout, has the regions +0 of 96 bytes, writable;
+96 of 5 bytes, read-only; and +10,341 of 87 bytes, writable, from 2^34. Its statics are +0, 96 bytes, aligned to 8;
the data, +96, 5 bytes, aligned to 1; +10,341, 3 zero bytes, aligned to 1; +10,344, 80 bytes, aligned to 8, from the
rent epoch into the program's id; and +10,424, the id's last 4 bytes, aligned to 1. The second, in the old layout, has
three statics, one for each region, all aligned to 1.

What the statics hold is what Agave writes there: the flags as section 4 says, every rent epoch as `u64::MAX`, which
Agave writes for every account (`serialization.rs`, lines 423 and 583) and a case does not carry
(`docs/seams/cases.md`), and the account pointers of `direct_account_pointers_in_program_input` as pointers to each
position's entry (lines 605 to 621), so that they hold the entries' addresses at every placement, as at Agave's.

## 4. A repeated account's flags

The loader's input gives each place its flags, as a case does, and the loader gives every place of an account the OR
of its places' flags before the program's own account is demoted (RQ-PLAT-018). The OR agrees with both ways in which
Agave builds an instruction:

- A top-level instruction takes each place's flags from the message, by transaction account, so all places of one
  account agree and the OR changes nothing (`program-runtime/src/invoke_context.rs`, lines 566 to 580). The message is
  also where the program's own account is demoted (`solana-message` 6.0.0, as `docs/vectors.md` reads it).
- A call from another program ORs the places' flags itself (`invoke_context.rs`, lines 398 to 459; `transaction.rs`,
  lines 472 to 495). It demotes nothing: the callee's own account keeps the flags its caller passes, so whether
  RQ-PLAT-018's demotion holds for a program called by another is for the loader to settle from these lines.

So the vectors' flags for each place come from how the harness builds the instruction, and no vector at the pin passes
one account twice with different flags (`docs/vectors.md`).

## 5. The layout

A read-only static that the backend builds at entry from Agave's input, little-endian, every field 8 bytes:

| Offset | Holds |
|---|---|
| 0 | `S`, the number of the input's statics |
| 8 | `P`, the number of positions |
| 16 | For each static of the input, in order: a pointer to it, then its size |
| 16 + 16 `S` | For each position: pointers to its entry, its key, owner, lamports, size and data, then its data's size when the instruction began. A repeat copies its first occurrence's |

The key, lamports and size lie at offsets 8, 72 and 80 of an entry in the aligned layout and 3, 35 and 43 in the old
one, where the owner comes after the data (`serialization.rs`, lines 413 to 424 and 572 to 584). With pointers,
neither the rows nor the library need to know which layout an input has. It is the loader's one export, which code
names by its id (`Typed.antt`, lines 148 to 161); every other part of the input is reached through its pointers, whose
provenance is the loader's, since the layout is read-only and no reply fills it.

## 6. What ADR-0005 keeps and loses

| ADR-0005 | Now |
|---|---|
| Its decision: one call, two events, and `finish` | Kept |
| Details, section 1, and section 6's loader paragraph: one writable static for the input, a layout of 16 bytes of offsets for each position | Replaced by sections 3 and 5 here |
| `invoke_footprint`: the input twice as operands, sent and filled whole | The layout as `row.list`; every static of the input sent and filled |
| `Place`, `place_of`, `key_of`, `is_writable_part`, `is_spare_part`, `size_fits`, `is_written_back` | Rewritten to read fields through the layout's pointers, and to judge each static |
| `finish`, as Bare's `silent_report` of one buffer | A row of its own that sends the list |
| Section 5, looser: an invoke with two different input operands may succeed | Gone: there are no input operands. Looser instead: an invoke with a layout that is not the loader's, which the routine refuses |
| Section 5, stricter: a pointer kept in the input loses its provenance at each reply | Kept for pointers that a program writes into the input; the layout's keep theirs |

The rows were T0, accepted by AnTT only for their form, and stay T0. The routine (S4) still gives Agave its own
structures, now from the layout's pointers.

## 7. Costs at the limits

At 255 accounts, none repeated, the input has at most `1 + 3 × 255 + 1 = 767` statics: the first region, each
account's data and the region after it, which may begin with bytes before its words, and the bytes after the last
region's words. The layout is then `16 + 16 × 767 + 56 × 255 = 26,568` bytes. ADR-0005's routine needs 22,752 bytes
more (its details, section 6). Agave's smallest heap is 32 KiB (`program-runtime/src/execution_budget.rs`, line 36,
`HEAP_LENGTH`; `solana-program-entrypoint` `src/lib.rs`, line 39). Building the layout reads each entry's size once,
and writes two words for each static and seven for each position. The rows' rewrite is estimated at 200 lines.

A Rattle program cannot walk the input from `r1` by offsets, as the entrypoint does (`solana-program-entrypoint`
`src/lib.rs`, lines 397 to 454), since each step from one region into the next leaves its static's block.

## 8. The placement

Beside the loader, `spec/solana` will state, as AnTT that this record does not check:

```antt
-- Where Agave puts each static of an input: its id, and the VM address of its first byte.
placed_at : Input → List (StaticId × ℕ)

-- A placement of Rattle's that puts each static of the input where Agave does.
PlacesAsSolana : Input → Placement solana → Type 0
```

`placed_at` starts at `MM_INPUT_START`, 2^34 (sbpf `src/ebpf.rs`, line 51), and follows section 2. The obligation,
proved (T2): for every input that `may_give` allows, each static of the input, at its place and with its type's size
and alignment, passes `allocate`, one after another. It covers the input's statics only. Where the layout, the
program's own statics, its stack and its heap go is the backend's choice, and their place beside these is the
backend's to prove. ADR-0010's `regions` and `addresses` claims compare `placed_at` with each vector, joining the
statics that tile a region.

## The counts

`serialization.txt` is the decoded vectors that `docs/vectors.md`, Counts, makes, outside every repository. Then:

```sh
awk '
function flush() { if (!name) return; n++; if (nr > 1) multi++; if (ro) withro++; if (gap) withgap++ }
/^case / { flush(); name = $2; nr = 0; ro = 0; gap = 0; last = -1; part = 0 }
/^input \{/ { part = 1 } /^output \{/ { part = 2 }
part == 2 && /^  vm_input_memory_regions \{/ { nr++; at = ""; size = 0; w = 0 }
part == 2 && /^    vm_address: / { at = $2 }
part == 2 && /^    region_size: / { size = $2 }
part == 2 && /^    is_writable: true/ { w = 1 }
part == 2 && /^  \}/ && at != "" { if (!w) ro = 1; if (last >= 0 && at + 0 > last) gap = 1; last = at + size; at = "" }
END { flush(); print n, "vectors;", multi, "with more than one region;", withro, "with a read-only one;", withgap, "with unmapped space between two" }
' serialization.txt
awk '/^case / { name = $2 } /^  vm_input_memory_regions \{/ { open = 1; size = -1 } /^    region_size: / { size = $2 }
/^  \}/ { if (open && size == -1) empty[name] = 1; open = 0 } END { for (k in empty) c++; print c, "with a region of no bytes" }
' serialization.txt
```

They print `1000 vectors; 1000 with more than one region; 1000 with a read-only one; 674 with unmapped space between
two` and `97 with a region of no bytes`. Protobuf's text form leaves out a field that is zero or false, so a region
with no `region_size` line has no bytes, and one with no `is_writable` line is read-only.
