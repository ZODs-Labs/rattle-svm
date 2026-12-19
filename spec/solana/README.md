# The Solana model

What Rattle's logic needs to know about Solana, in AnTT, so that `IsVerified` can judge a program that runs there
(ADR-0001). It is trusted: it is believed, not proved, and is to be tested against real validators. So far it holds
the target, `solana` in `src/Target.antt`. The limits, the call table and the loader come later.

## Checking it

From the repository's root, with `RATTLE_DIR` and `TOOLCHAIN_OUT` set as for `toolchain/run-antt`:

| What it does | Command |
|---|---|
| Checks the model | `toolchain/run-antt spec/solana antt check --no-cache src` |
| Checks its facts, in `tests/` | `toolchain/run-antt spec/solana antt check --no-cache tests/src` |
| Both, and shows that each broken twin in `tests/broken/` is refused for the words in its `reason`, beside a harmless twin that is accepted | `toolchain/check-cases spec/solana` |

Every project here is checked from `spec/solana`, since `tests/` and each twin mount it by a relative path, and
`run-antt` mounts only the folder that it is given. `toolchain/README.md`, Cases, says what a twin's folder holds.

## The target

Each row gives a field of Rattle's `Target` (`rattle/logic/semantics/language/src/Target.antt`), our value, why,
and where that is defined, from the sources below. `tests/src/Pins.antt` states once, for any target, what pins
each value. A fact in `tests/src/Target.antt` states it of `solana`, and a negative fact beside it shows that
it refuses a target with that value changed.

| Field | Value | Why | Source |
|---|---|---|---|
| `pointer_size` | `bits64` | An address is a 64-bit register plus an offset, and the input starts at 2^34, beyond 32 bits | [2] `doc/bytecode.md`, Registers; `src/ebpf.rs`, lines 37 to 51, `MM_REGION_SIZE` and `MM_INPUT_START`. [3] line 128, `pointer_width: 64` |
| `pointer_align` | 8 | Solana's Rust aligns a pointer to its 64 bits. Rattle's fact 1 asks that a pointer be aligned to its size | [3] line 130, the data layout's `p:64:64`. [5] `HostFacts.antt`, `SupportsAtomicPointers` |
| `int_max_align` | 8 | Solana's Rust aligns a `u128` to 8 bytes, and Agave aligns account data to that (ADR-0009) | [3] line 130, a data layout that names no `i128`. [4] `src/lib.rs`, line 380, `BPF_ALIGN_OF_U128`. [1] `program-runtime/src/serialization.rs`, line 155 |
| `endianness` | `little_endian` | Agave writes every number of a program's input least significant byte first; the VM loads only a little-endian ELF. The VM's own loads take the host's order, so a big-endian host is open (ADR-0001) | [1] `program-runtime/src/serialization.rs`, lines 405 to 436 and 568 to 614, `to_le`. [2] `src/elf.rs`, line 511, `ELFDATA2LSB`; `src/memory_region.rs`, lines 915 and 956, `read_unaligned`. [3] line 100 |
| `max_atomic_size` | 8 | A load or a store of up to 8 bytes is one instruction, and a program has one thread, so each is atomic. Rattle's lemmas need a word to fit an atomic (ADR-0004) | [2] `doc/bytecode.md`, Memory Load and Store, `ldxdw` and `stxdw`. [3] lines 108 and 116 |
| `has_fetch` | false for every operation and size | No sBPF instruction reads, changes and writes memory at once, and our backend refuses every read-modify-write atomic (ADR-0004). Rattle still counts adding and subtracting as one instruction on every target, so the refusal is the backend's | [2] `doc/bytecode.md`, the opcode tables. [5] `Target.antt`, the note on `has_fetch` |
| `page_size` | 4096 | No source gives a page that a program can map: sBPF's memory is regions of 2^32 bytes, and Agave's only page, of 32 KiB, is a unit of what the heap costs. Rattle's logic reads the page size only where it maps, unmaps or remaps pages, and its facts ask it to be a power of two and, by fact 0, a multiple of 4096. With `has_mapping` false no step of a program reads it, so the backend's check at entry needs nothing of it, and 4096, the smallest that the facts allow, will do | [2] `src/ebpf.rs`, `MM_REGION_SIZE`. [1] `program-runtime/src/vm.rs`, `calculate_heap_cost`. [5] `rattle/logic/semantics/memory/src/Proofs/Memory.antt`, line 162, and `rattle/logic/sep/src/Operations/Allocation.antt`, where pages are mapped; `Values.antt`, `IsValidTarget`; `HostFacts.antt`, `Supports`; `rattle/logic/semantics/README.md`, Big ideas |
| `has_system_calls` | true | A `call` whose source register is 0 names a system call by the hash of its name, and Agave registers each one | [2] `doc/bytecode.md`, Control Flow; ADR-0004's details. [1] `syscalls/src/lib.rs`, line 312, `create_program_runtime_environment` |
| `has_mapping` | false | No system call that Agave registers maps, unmaps or remaps memory; the regions are set before a program starts, and `sol_alloc_free_` hands out bytes of the fixed heap | [1] `syscalls/src/lib.rs`, `create_program_runtime_environment`; `program-runtime/src/vm.rs`, `configure_program_regions`; `program-runtime/src/invoke_context.rs`, line 150 |
| `has_threads` | false | A program runs on one thread, sBPF has no atomic instruction, and no system call starts a thread | [3] line 116, `singlethread: true`. [2] `doc/bytecode.md`. [1] `syscalls/src/lib.rs`, `create_program_runtime_environment` |
| `has_thread_locals` | false | sBPF has no register for a thread pointer, and its loader for version 3 maps only read-only data and code | [2] `doc/bytecode.md`, Registers; `src/elf.rs`, lines 495 to 567, `load_with_strict_parser` |

The facts also show that `solana` meets what Rattle's logic asks of a target, `IsValidTarget`, and that every host
on it meets facts 0 and 1, which every function asks of its host ([5]).

## What the facts do not show

They show that the record holds these values, and AnTT checks them. That the values are Solana's rests on reading
the sources, which is tier T0: nothing compares them with a running validator yet. `has_threads` and `has_mapping`
being false make Rattle's type checker refuse a program that starts a thread or maps memory; `has_fetch` refuses
nothing by itself.

## Sources

1. `anza-xyz/agave` at tag `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`, its latest release. Its
   `Cargo.toml`, line 499, pins `solana-sbpf` `=0.27.0`.
2. `anza-xyz/sbpf` at tag `v0.27.0`, commit `da5dbc0f016706258c47099faabb92dd10b89c85`, the VM crate of [1].
3. `anza-xyz/rust` at tag `solana-tools-v1.59`, commit `96d65bc2274905d78759be45f7be7389411dfbae`, which
   platform-tools v1.59 builds: `compiler/rustc_target/src/spec/base/sbf_base.rs`.
4. `solana-program-entrypoint` 3.1.1 from crates.io, the version that `Cargo.lock` of [1] pins.
5. `anthropics/rattle` at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`: `rattle/logic/ownership/src/Values.antt`
   and `rattle/logic/descriptions/src/Linking/HostFacts.antt`, besides the files named above.
