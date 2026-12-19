# The Solana model

What Rattle's logic needs to know about Solana, in AnTT, so that `IsVerified` can judge a program that runs there
(ADR-0001). It is trusted: it is believed, not proved, and is to be tested against real validators. So far it holds the
target, `solana` in `src/Target.antt`, with `src/TargetFacts.antt`, which proves what Rattle's logic asks of it, the
limits of a build, `solana_limits` in `src/Limits.antt`, and the loader's inputs: `src/Input.antt` says which a
validator may give a program, `src/Model.antt` gives the model of an input that `main`'s claim reads, and
`src/Compiled.antt` the flags of a top-level instruction compiled alone; `src/Serialization.antt` lays an input out as
Agave does, and `src/Loader.antt` gives it as statics, the loader that `IsVerified` takes, and reads from them what a
serialization vector records. `src/Table.antt` is the system-call table that `IsVerified` takes, whose rows read what
`src/Lists.antt`, `src/Invoke.antt` and `src/ReturnData.antt` define, and `src/Finishing.antt` says what every claim
must imply of a `finish`. `src/Layout.antt` is the one definition of the layout's words, which the loader writes and the
rows read. `signatures/src/` holds the signature a crate assumes of each system call, and `theory/fits` proves that each
fits its row. Seam S3, `docs/seams/events-and-calls.md`, states the calls for the library, the programs and `verify`.

## Checking it

From the repository's root, with `RATTLE_DIR` and `TOOLCHAIN_OUT` set as for `toolchain/run-antt`:

| What it does | Command |
|---|---|
| Checks the model | `toolchain/run-antt spec/solana antt check --no-cache src` |
| Checks its facts, in `tests/` | `toolchain/run-antt spec/solana antt check --no-cache tests/src` |
| Both, and shows that each broken twin in `tests/broken/` is refused for the words in its `reason`, beside a harmless twin that is accepted | `toolchain/check-cases spec/solana` |
| Checks the facts about the signatures, in `signatures/tests/`, on the patched copy of Rattle that `toolchain/copy-rattle` makes | `RATTLE_COPY=<copy> toolchain/run-antt spec/solana/signatures/tests antt check --no-cache src` |

Every project here but the signatures' facts is checked from `spec/solana`, and `tests/` and each twin mount it by a
relative path, which `run-antt` resolves, as it runs a folder of this repository at its place in the repository
(`toolchain/README.md`, Commands). The signatures' facts mount only Rattle's logic, and check on the copy alone: the
pinned checkout has no library of Solana's signatures, so AnTT refuses the project before it reads a fact. Each command
above but the last checks on the copy too, with `RATTLE_COPY` set. `toolchain/README.md`, Cases, says what a twin's
folder holds.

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

## The limits

`IsVerified` takes the limits of a build as Rattle's `CompilationConfig` ([5]
`rattle/logic/semantics/language/src/Limits.antt`), which holds one value. A fact in `tests/src/Limits.antt` pins it,
as `tests/src/Pins.antt` states, and a negative fact beside it shows that the pin refuses it changed.

| Field | Value | Why | Source |
|---|---|---|---|
| `max_type_depth` | 128 | How deeply a program's types may nest by value or through associated types before generic code that lays one out aborts. No fact of Solana's fixes it: Rattle's build picks it for all of a program's crates, and refuses code built with another. 128 is the compiler's default, which Rattle's own tests take too, and a guarantee holds for its depth and any larger one, so a smaller depth would make it say less | [5] `rattle/compiler/limits/src/lib.rt`, line 120, `DEFAULT_TYPE_DEPTH`; `rattle/docs/REFERENCE.md`, line 448; `rattle/logic/guarantees/README.md`, line 34; `rattle/logic/semantics/language/tests/src/Targets.antt`, line 40 |

### What `IsVerified` does not take

sBPF and Agave limit a run in five more ways. None of them is a field of Rattle's `CompilationConfig`, `Target` or
`Loader`, so no guarantee states them: they are the backend's to meet.

| Limit | Value | Source |
|---|---|---|
| A function's frame | 4,096 bytes | [2] `src/vm.rs`, line 52, `DEFAULT_STACK_FRAME_SIZE`. [1] `program-runtime/src/execution_budget.rs`, line 87 |
| Call depth | 64 calls, one within another | [1] `execution_budget.rs`, line 24, `MAX_CALL_DEPTH`, which `syscalls/src/lib.rs`, lines 341 and 342, gives the VM with the frame size |
| Stack | 262,144 bytes, a frame for each call | [2] `src/vm.rs`, lines 148 to 150, `stack_size` |
| Heap | 32,768 bytes, or what the transaction requests: a multiple of 1,024 bytes up to 262,144 | [4] `src/lib.rs`, line 39, `HEAP_LENGTH`. [1] `execution_budget.rs`, lines 35, 36 and 88; `compute-budget-instruction/src/compute_budget_instruction_details.rs`, lines 105 to 119 and 191 to 194 |
| Compute units | What the transaction requests, or 200,000 for each instruction that runs a program; 1,400,000 at most, shared by all of the transaction's instructions | [1] `execution_budget.rs`, lines 26 and 31; `compute_budget_instruction_details.rs`, lines 121 to 128 and 211 to 218 |

Rattle's semantics lets a run end with a stack overflow wherever it reserves room for a frame or a scope, and a run
that runs out of stack or heap meets any `ensures` ([5] `rattle/logic/semantics/machine/src/Machine.antt`, lines 58
to 64; `rattle/logic/guarantees/src/Guarantee.antt`, lines 69 to 71; `rattle/logic/guarantees/README.md`, line 34).
So a run that sBPF stops at its frame, its call depth or its heap is a run of the model that ends so, provided the
compiled program fails the instruction there and has touched nothing outside its memory: that is the backend's duty.
Compute units have no counterpart in Rattle. A run that uses them all fails the instruction partway, so its events
are a prefix of a run of the model: the claim's `always` holds of them, and its `ensures` and `terminates` say
nothing of it. A total program, proved to end, can still fail on Solana for want of compute units.

## The loader's inputs

An `Input` is what Agave holds for one instruction when it serializes the program's input, with
`virtual_address_space_adjustments` and `account_data_direct_mapping` on, as in every serialization vector
(`docs/vectors.md`): every account of the transaction, the instruction's places with the flags that the instruction
gives them, its data, and whether `direct_account_pointers_in_program_input` is on. Its fields are those of a case in
`docs/seams/cases.md`, so the conformance harness builds one from a case field by field and then applies `as_compiled`
(below). A claim on Rattle's statements route reads the input through `model_of` (`src/Model.antt`), a tree of numbers
that holds every field, as Rattle's descriptions keep Linux's `started_with`; `input_in` reads it back, and `reads_back`
proves that nothing is lost. `may_give` allows an input only if each of these holds; a negative fact in
`tests/src/Giving.antt` refuses an input that breaks one alone, and for each bound a fact allows an input at it: 10,240
bytes of instruction data, 255 places, a balance of 2^64 - 1, and, for every account, since a list of 10 MiB is too long
to evaluate, data of 10,485,760 bytes.

| Clause | Why | Source |
|---|---|---|
| Each account's address and owner are 32 bytes | Agave writes each as a `Pubkey` | [1] `program-runtime/src/serialization.rs`, lines 416, 420, 578 and 579 |
| Each account's balance is below 2^64 | Agave writes it as a `u64` | [1] `serialization.rs`, lines 417 and 580 |
| Each account's data is bytes, at most 10,485,760 of them | `MAX_ACCOUNT_DATA_LEN`, past which no account can be resized | [1] `transaction-context/src/lib.rs`, line 19; `transaction-context/src/transaction_accounts.rs`, lines 348 to 355 |
| The instruction has at most 255 places | `MAX_ACCOUNTS_PER_INSTRUCTION`; serialization fails past it | [1] `transaction-context/src/lib.rs`, line 17; `serialization.rs`, lines 265 to 268 |
| Each place names an account of the transaction | A top-level instruction's indexes are looked up by an `expect`, and serialization unwraps each look-up | [1] `program-runtime/src/invoke_context.rs`, lines 566 to 569; `serialization.rs`, lines 274 to 286 |
| Places that name one account carry the same flags | A top-level instruction takes each place's flags from the message, by account; a call from another program ORs its places' flags and copies them to each | [1] `invoke_context.rs`, lines 566 to 580 and 398 to 459; `transaction-context/src/transaction.rs`, lines 472 to 495 |
| The instruction data is bytes, at most 10,240 of them | `MAX_INSTRUCTION_DATA_LEN`, which a call from another program checks. A top-level instruction lies in a transaction, which `Bank::verify_transaction` refuses past `PACKET_DATA_SIZE` bytes, or past 4,096 for a v1 transaction | [1] `transaction-context/src/lib.rs`, line 18; `program-runtime/src/cpi.rs`, line 215; `runtime/src/bank.rs`, lines 5734 to 5745. [6] `src/versions/v1/mod.rs`, line 27 |
| The program is an account of the transaction | Serialization fails with `MissingAccount` otherwise | [1] `serialization.rs`, line 270; `transaction-context/src/transaction.rs`, lines 264 to 271 |

`may_give` allows any flags beyond that, the program's own account writable among them: a program called by another
gets the flags that its caller passes, and nothing demotes its own account (`invoke_context.rs`, lines 398 to 459).

## Flags

How a top-level instruction gets its flags is the message's: an account is writable unless the message calls it as a
program and holds no upgradeable loader, or reserves it, and a place takes its account's flags ([6] `src/lib.rs`,
lines 214 to 268; [1] `invoke_context.rs`, lines 566 to 580). A conformance vector records each place's flags before
that, and its harness compiles the instruction into a message of the program and the instruction's accounts alone
(`docs/vectors.md`, Serialization vectors). `as_compiled` does what that harness does: each place takes the OR of its
account's places' flags, and the program's own account is read-only unless the upgradeable loader is the program or
an account of the instruction. On chain the message also holds the transaction's other accounts and instructions, and
`may_give` allows whatever flags they give. The upgradeable loader's address, `BPFLoaderUpgradeab1e11111111111111111111111`,
is decoded from base58 ([7] `src/lib.rs`, line 17).

## Serialization

`src/Serialization.antt` lays an input out as Agave does with both address-space features on: as pieces, each a run
of the VM's input addresses that one region maps, after the address space that no region maps, with the zero bytes of
the buffer before it that no region maps. Where each lies is not the pieces': `src/Loader.antt` cuts them into
statics, keeping one running sum of addresses from `MM_INPUT_START`, and reads from the statics what a serialization
vector records (`docs/vectors.md`), below. `tests/src/Layouts.antt` pins `MM_INPUT_START`, and gives, on hand-built
inputs of the shapes of the three vectors that `docs/vectors.md` checks by hand, the regions and addresses recorded
there, as the numbers it records, and the whole buffer, worked out by hand from the lines named beside it. Lines are
of [1] `program-runtime/src/serialization.rs` unless another file is named.

| Rule | Source |
|---|---|
| The input starts at 2^34, `MM_INPUT_START` | [2] `src/ebpf.rs`, lines 41 and 51 |
| A program that the deprecated loader, `BPFLoader1111111111111111111111111111111111`, owns gets the old layout, and every other program the aligned one | Lines 270 to 272 and 294 to 322; [7] `src/lib.rs`, line 13, decoded from base58 |
| The buffer begins with the number of places, as 8 bytes | Lines 405 and 568 |
| An account's entry, up to its data: in the aligned layout the marker 255, signer, writable, executable, 4 zero bytes, key, owner, lamports and data length; in the old layout the marker, signer, writable, key, lamports and data length | Lines 572 to 582 and 413 to 418; [4] `src/lib.rs`, line 42, `NON_DUP_MARKER` |
| The flags are the place's own, which `may_give` holds equal for every place of an account | Lines 573 to 575 and 414 to 415 |
| A repeated place writes the position of its account's first place, padded to 8 bytes in the aligned layout | Lines 596 to 597 and 410 |
| Before an account's data the buffer's region closes, and the data is a region of its own, writable if the place is writable and the program owns the account (`can_data_be_changed`) | Lines 146 to 208 and 56 to 69; [1] `transaction-context/src/instruction_accounts.rs`, lines 337 to 356 |
| In the aligned layout, 10,240 addresses after the data are in no region, `MAX_PERMITTED_DATA_INCREASE`; then Agave writes 8 zero bytes, and the next region starts at those of them that align the rest to 8 | Lines 170 to 205; `solana-account-info` 3.1.1, `src/lib.rs`, line 23, as `docs/vectors.md` reads it |
| After the data, the aligned layout has the rent epoch; the old layout has the owner, executable and rent epoch | Lines 583 and 419 to 424 |
| The old layout reserves nothing, and maps no region for an account with no data | Lines 170 to 188 |
| Every rent epoch is `u64::MAX` | Lines 423 and 583 |
| The buffer ends with the instruction data's length, the data and the program's key | Lines 436 to 438 and 601 to 606 |
| With `direct_account_pointers_in_program_input`, in the aligned layout alone, the buffer then has zeros to a multiple of 8 and each place's entry address, in the last region | Lines 548 to 553 and 605 to 621 |
| A field's address is where the VM maps the buffer byte that it starts at | Lines 111 to 144 and 210 to 217 |

A shared account whose data can be changed is mapped read-only until its first store, which maps it writable
(lines 56 to 69; `transaction-context/src/transaction.rs`, lines 678 to 790). The model makes it writable, as the
program sees it; the vector reader's rule is the same, and agrees with all 1,000 vectors (`docs/vectors.md`).

## The statics

`src/Loader.antt` gives `solana_loader : Loader Input` (Rattle's `rattle/logic/guarantees/src/Verified.antt`, lines
25 to 28), as ADR-0011 decides. Its statics are, in the VM's order, one for each region of the input or each part of
one, and then the layout:

- A buffer region of the aligned layout is cut at its first and last multiples of 8: the 64-bit words between are a
  static of `u64`s, aligned to 8, and the one to seven bytes before and after are statics of bytes, aligned to 1.
  Rattle may place a static wherever its type's alignment allows, and rounds an aligned type's size up to its
  alignment ([5] `rattle/logic/semantics/memory/src/Memory.antt`, lines 82 to 91;
  `rattle/third_party/rust/logic/semantics/language/src/Layout/Rules.antt`, line 112), so only whole words can be
  aligned to 8. A cut with no bytes is no static.
- An account's data is one static, of its bytes as Agave maps them, aligned to 8 where its address and size are
  multiples of 8; in the aligned layout an account with no data has a static of no bytes, as its region of no bytes,
  and in the old layout none, as Agave maps none. It is writable to Rattle if the instruction passes the account
  writable, since a reply of `invoke` may fill it, even where Agave maps it read-only because the program does not own
  it; data passed read-only stays read-only (ADR-0014). A part keeps Agave's writability of its region as well, which
  `regions` reads. The account pointers are a static of
  pointers, each to the static that holds that entry, after the zeros that align them, cut from the last region. The
  old layout pads nothing, and each region of it is one static of bytes.
- The layout, read-only, holds the number of the input's statics and of the places, a pointer to each static and its
  size, for each place pointers to its entry, key, owner, lamports, size and data, and its data's size when the
  instruction began, then the program's key as 4 words, each 8 of its bytes least significant first, a pointer to the
  instruction data and its size, and then the number of the statics that a reply may fill, every buffer static and
  the data of each account passed writable, and a pointer to each and its size (ADR-0017). A repeated place has its
  first place's. A static of no bytes has the pointer 0 in both lists, as Rattle's `IsList` asks, and so does
  instruction data of no bytes; a place's data pointer still names its static. The key is the loader's copy, since
  the statics can split its last bytes off; the instruction data always lies in one static, in the aligned layout the
  last region's words, since the key follows it.
  `src/Layout.antt` gives the word index of each, and the loader writes the layout through it. It is the loader's one
  export, and the backend builds it at entry, where it chooses.
- The input's statics have the ids from 3001 on, and the layout 3000, beside Linux's 2000 to 2002
  ([5] `rattle/logic/linux/inputs/src/Inputs.antt`, lines 38 to 47). Each static's first value is built by Linux's
  `constants_of` (the same file, lines 49 to 51), which `src/Loader.antt` imports from `RattleLinuxInputs.Inputs`.

At 255 accounts of one byte of data each, the most statics that ADR-0011, section 7, counts, the loader gives 767
statics and a layout of 4,352 words, as `tests/src/Statics.antt` shows: 3,327 before the list of the 512 buffer
statics that a reply may fill, which adds 1,025. A buffer region gives at most three statics, the last four, and each
account's data one, so n places give at most 4n + 4 statics, 1,024 at 255, the most that Rattle's list signatures
allow; this is read from `cut_buffer` and `parts_from`, not proved.

`placed_at` gives each static of the input by its id with the VM address of its first byte, and
`PlacesAsSolana input placement` says that a placement of Rattle's puts each where Agave does; the layout's place is
the backend's. `tests/src/Statics.antt` shows on hand-built inputs how the regions are cut and typed, where each static
lies, what the layout points to, and which statics are writable to Rattle. `tests/src/Layouts.antt` reads each
hand-checked input's layout as the program would, each static placed where `placed_at` says, and shows that the places
that `invoke`'s row reads there are `account_addresses`, and its list the statics that a reply may fill.

## Rattle admits the placement

A guarantee holds for every placement that Rattle's `allocate` admits: not at 0, aligned to the static's type, below
2^64 and clear of the blocks before it ([5] `rattle/logic/semantics/machine/src/Machine.antt`, lines 180 to 184;
`rattle/logic/guarantees/src/Guarantee.antt`, lines 116 to 125; `rattle/logic/semantics/memory/src/Memory.antt`,
lines 82 to 91). `IsVerified` asks only that some placement starts (`Verified.antt`, lines 37 to 40), so that Agave's
is one of them has to be shown, or a guarantee would say nothing of the real run (HZ-3).

`admits`, in `theory/host/src/Admission.antt`, proves it of add_static's own step (T2). For every input that `may_give`
allows, any declarations on the Solana target in which types may nest, any placement for which `PlacesAsSolana` holds,
and any memory whose blocks all end by 2^34, it places each static of the input, one after another, as `add_static` does
(`rattle/logic/semantics/machine/src/Statics.antt`, lines 72 to 94): it instantiates the static's terms, lays out its
type by Rattle's `type_layout`, and allocates a block at `placement.of_static` of its id with that layout's size and
alignment. Its parts:

- Rattle's layout of each static's type, `part_laid_out`: on any target with 8-byte words whose types may nest, an
  array of n `u8`s has size n and an array of n `u64`s or n raw pointers size 8n, if no larger than the target's
  largest type, each aligned as its element; on Solana, that is to 1 and to 8.
- The statics ascend: each piece starts after the gap that follows the one before it and is cut into statics that
  tile it, and a static typed as words or pointers starts at a multiple of 8, since the cut types it so only there.
- The whole input spans at most 2^32 addresses, which `may_give`'s bounds on keys, data, places and instruction data
  give, so it fits the VM's input region and ends below 2^64.

The rest of `add_static`, its check that no block holds the static's id yet and that each first value encodes at its
layout, is `InputsLoad`, which `theory/host/src/Loading.antt` proves (T2) for every program that the host admits. A
guarantee for a program on Solana still needs, beyond these:

- that the program's own statics, which `loaded` adds before the input's (`Verified.antt`, lines 30 to 35), and every
  other block allocated before them end by 2^34;
- the layout's place, which the backend chooses, clear of the input's statics;
- the whole initial memory as the VM sets it, the stack, the heap and the program's code among it; and
- the registers at entry, through which the backend finds the input and builds the layout.

## What the conformance harness reads

The harness in `theory/conformance` builds an `Input` from a case of `docs/seams/cases.md` field by field, and takes it
through `as_compiled`, as the vectors' harness compiles each instruction. Then it reads, from `src/Loader.antt`, what
the statics give: their addresses come from the one running sum of `parts`, which `placed_at` gives too.

| Comparator | Reads |
|---|---|
| `may_give_input` | `solana_loader.may_give`, which is `may_give` |
| `gives_recorded_hash` | `serialized_buffer`: each static's buffer bytes, and the account pointers' values, after the zeros that no region maps, which is the buffer whose XXH64 a vector records |
| `gives_recorded_regions` | `regions`: the statics of each piece joined back into its region |
| `gives_recorded_addresses` | `account_addresses`: for each place, the addresses of its key, owner, lamports and data, read from where the statics of its entry end, and its original data length |
| `gives_data_region_bytes` | `data_region_bytes`: for each place, the bytes of the static that holds its account's data |

## The calls

`src/Table.antt` gives `solana_calls`, the table of rows that `IsVerified` takes as its `system_calls` ([5]
`rattle/logic/guarantees/src/Verified.antt`, line 51), one for each call of ADR-0005 as ADR-0011 amends it and for
Rattle's `report`. A row is Rattle's `SystemCall` ([5] `rattle/logic/semantics/denotation/src/Platform.antt`, lines 55
to 69): what the call loads first (`header`, `list`), what its operands send and fill (`footprint`), what it refuses to
be sent (`accepts`), whether it ends the program (`exits`), and which replies it allows (`allows`), among them one that
fills nothing (`can_answer`). Where Agave fails the instruction, the model's call waits forever; a row may also allow a
reply that Agave never gives, which keeps every claim true of Agave (ADR-0005, details sections 3 and 5). Lines are of
[1] unless another source is named.

| Row | It sends, fills and answers | Source |
|---|---|---|
| `report` | Rattle's panic text: Bare's `silent_report`, which sends the text and answers 0. Agave's `sol_panic_` fails the instruction, so the backend compiles `report` to `sol_log_` or to nothing | [5] `rattle/logic/statements/src/Linking/Bare.antt`, lines 38 to 48. `syscalls/src/lib.rs`, lines 715 to 737 |
| `log` | `sol_log_`: Bare's `silent_report`, one buffer sent, the answer 0 | `syscalls/src/lib.rs`, line 369; `syscalls/src/logging.rs`, lines 5 to 37 |
| `set_return_data` | `sol_set_return_data`: one buffer sent, of 1,024 bytes at most, `MAX_RETURN_DATA`; the answer 0 | `syscalls/src/lib.rs`, lines 446 and 2101 to 2141 |
| `get_return_data` | `sol_get_return_data`: a room and an id filled; it copies as much of the return data as the room holds, and the id only if it copied some, and answers the whole size. The trace fixes the data: none at the start, what the program set, or anything once an invoke has replied | `syscalls/src/lib.rs`, lines 447 and 2143 to 2190; `program-runtime/src/invoke_context.rs`, lines 668 to 670 |
| `invoke` | A call to another program through `sol_invoke_signed_c`: the callee's place, metas as `SolAccountMetaV2` has them, instruction data, flat signer seeds and the layout are sent; then the start and length of the layout's list of the statics that a reply may fill, which the call loads, sending and filling each static of it. A success answers 0, to a request that Agave and the runtime routine pass on, and changes only the owner, lamports, size and data of accounts that a meta makes writable, and data past a named account's size as sent; a size grows by 10,240 at most, and stays within 10 MiB. The error that fills nothing is allowed, as every row must | `syscalls/src/lib.rs`, line 450; `program-runtime/src/cpi.rs`, lines 106 to 113, 205 to 222, 745 to 775, 838 to 850, 1044 and 1045, 1050 to 1090, 1250, 1294 to 1311 and 1392 to 1471; `program-runtime/src/vm.rs`, lines 476 to 482; ADR-0005, details, table A, for the limits on seeds |
| `finish` | The final state of the input: a list of buffers sent, in Rattle's form for Linux's `writev`, a descriptor that the row only shows, the list and its length; the answer 0. It compiles to no instruction, and Agave reads the input back once the program returns. The row accepts any list, so the backend and the library must send the layout's list of the input's statics and store nothing after the reply (seam S3) | ADR-0005; ADR-0011. `program-runtime/src/vm.rs`, lines 507 to 510 |
| `exit` | A status of one byte, and the program stops. The backend compiles `exit(n)`, with `n` not 0, to `abort`, which fails the instruction | ADR-0005. `syscalls/src/lib.rs`, lines 363 and 696 to 713 |

`invoke` names an account by its place in the program's input, and finds each field of it through the layout's
pointers (ADR-0011, details section 5), so the row reads both layouts alike. It accepts every request, and its
`allows` gives no success to one that Agave refuses as the call starts (flags above 1, more than 255 metas or 10,240
bytes of data, more than 16 signers, 16 seeds or 32 bytes in a seed), nor to one in forms that only the runtime
routine reads (metas not in units of 4 bytes, a meta's place past the layout's, seeds not in the flat form), so the
test lives in one place and the signature needs none. If two named entries show one key, Agave may take either's
account, and the row allows any success. Seam S3 lists what the runtime routine must refuse by failing the
instruction, which is no reply: those forms, a callee's place past the layout's, and a list or layout that is not
the loader's.
`src/Finishing.antt` states `EndsByFinish`: a claim's program asks nothing once a finish has replied, ends a success
with a finish, and makes none when it fails. Seam S3, Where the rows are looser or stricter than Agave, lists where
the rows differ from Agave, in place of ADR-0005, details section 5.

**What a reply may fill.** Rattle fills a buffer by a store ([5] `rattle/logic/semantics/machine/src/World.antt`,
lines 200 to 209 and 278 to 282), and a store into a read-only block is undefined. So `invoke` fills only the statics
that Agave may change for the caller, every buffer static and the data of each account passed writable, and those are
writable to Rattle (ADR-0014). Data passed read-only is never filled: Agave writes back an account only if the
callee's instruction passes it writable (`program-runtime/src/cpi.rs`, lines 1038, 1039, 1057 and 1250), which an
account passed read-only to the caller cannot be (`program-runtime/src/invoke_context.rs`, lines 363 to 367), so a
claim reads that data from the input. The cost: the model lets a program store into the data of an account passed
writable that it does not own, which Agave maps read-only and fails the instruction for; the library's safe interface
never makes such a store (RQ-PLAT-031), and no claim may say that a proved program never faults.

## The broken twins

Each case in `tests/broken/` edits one thing and states of it the predicate that a fact states of the model, from
`tests/src/Pins.antt`, `tests/src/Rules.antt` or `tests/src/CallRules.antt`, which the twins mount: integers aligned to
16, threads on, a compiling that leaves the program's own account writable, one that merges no repeated flags, an
`invoke` row that lets a callee write back a key, and an `invoke` footprint that fills nothing. AnTT refuses each for
its own reason, a type mismatch at the pinned value. Beside each, a harmless twin writes the same thing another way that
gives the same value, and is accepted.

## The signatures

`signatures/src/` is the source of a library that only the patched copy of Rattle holds, as
`rattle/logic/solana/signatures`: a patch makes Rattle's generated logic read it in place of Linux's, and
`toolchain/copy-rattle` copies this folder in (ADR-0012, `toolchain/README.md`, The patched copy). It has no project
file of its own here; the patch gives it one. A crate's theorem gives each call that a function makes the signature
that `signature_of` names, and a call with none gets no proof ([5] `rattle/logic/generated/src/Linking.antt`, line
33). It holds one signature for each row of the table. On the copy, `signatures/tests/src/Library.antt` pins the
library's whole list of signatures, and `signatures/tests/src/Calls.antt` shows that a crate's call to each gets its
signature, and a call to Linux's `write` none. `theory/fits` proves that each fits its row, as Rattle's `HasCallAs`
states it ([5] `rattle/logic/specs/src/SystemCalls.antt`, lines 625 to 642).

| Call | Signature | Why | Source |
|---|---|---|---|
| `report` | `returns_count [ sends_bytes ]`, Rattle's `report_signature`: the text sent, and an answer that counts no more bytes than were sent | Every target's `report` must fit it | [5] `rattle/logic/sep/src/Operations/Reports.antt`, lines 35 and 36 |
| `log` | `returns_number [ sends_bytes ] (λ _. true) (some 1)`: the message sent, and an answer below 1 | The row answers 0 alone | The calls, `log` |
| `finish` | `takes_buffers false at_cursor`: a descriptor, a list of buffers sent, and its length | Rattle's form for a call that reads a list of buffers from its operands and sends them, as Linux's `writev` does and ADR-0011 asks | [5] `rattle/logic/specs/src/SystemCalls.antt`, lines 72, 491 to 508 and 606 to 608 |
| `set_return_data` | `returns_number [ starts_as is_short_return, sends_bytes ] (λ _. true) (some 1)`: the bytes sent, which the caller shows are 1,024 at most, and an answer below 1 | The test is the row's, written again here, since this library cannot read spec/solana | The calls, `set_return_data` |
| `get_return_data` | `returns_word [ fills_bytes, fills_struct 32 ] (λ _. true)`: the room and the id filled, and nothing known of the answer | The answer is the whole size of the return data, which may exceed the bytes copied | The calls, `get_return_data` |
| `invoke` | `updates_list [ takes_u32, sends_bytes, sends_bytes, sends_bytes, sends_bytes ] (λ _. true) (some 1)`: the callee's place, the metas, data, seeds and layout sent, then a list of at most 1,024 statics, each sent and filled, and an answer below 1 | No shape of Rattle's both sends and fills a list after other buffers, so patch 0002 adds this one (ADR-0014) | The calls, `invoke`. `toolchain/patches/0002-specs-give-a-signature-that-updates-a-list.patch` |
| `exit` | `stops_program`: it takes a status of one byte and stops the program | The library answers a failed call by `exit(1)`, and the backend compiles `exit(n)` with `n` not 0 to Agave's `abort`, which fails the instruction (ADR-0005) | [5] `rattle/logic/specs/src/SystemCalls.antt`, lines 78, 79 and 126. [1] `syscalls/src/lib.rs`, lines 695 to 713, `SyscallAbort` |

`commands` is empty: no row of ADR-0005 stands for one command of a call, as Linux's `ioctl_tcgets` stands for one of
`ioctl`'s ([5] `rattle/logic/linux/signatures/src/Commands.antt`, line 49). Agave does register calls that take a
command, such as `sol_curve_group_op`, which takes a curve and an operation ([1] `syscalls/src/lib.rs`, lines 405 and
1265 to 1271); none of them has a row. `look_up` is a copy of two lines of Rattle's
`rattle/logic/linux/signatures/src/Signatures.antt`, lines 203 and 204: the generated logic imports it from this
library, and importing Linux's would make this library mount Linux's.

## What the facts do not show

They show that the records and functions hold these values, and AnTT checks them. That they are Solana's rests on
reading the sources, which is tier T0, but for the three hand-checked shapes of `docs/vectors.md`, whose regions and
addresses the model gives as recorded there and whose whole buffer as worked out by hand from Agave's source; the
conformance run judges the rest against every vector. The admission of the placement is proved (T2) of this model and
Rattle's `add_static`, not of Agave. `has_threads` and `has_mapping` being false make
Rattle's type checker refuse a program that starts a thread or maps memory; `has_fetch` refuses nothing by itself.
The limits' one value is the default of Rattle's compiler, not a fact of Solana's, and sBPF's frame, call depth,
stack, heap and compute units are outside the model (The limits).

The model is stricter than Agave where a program grows an account's data: a store past the data is undefined, so a
program that reallocates cannot be proved, and a callee that grows an account leaves bytes past its static that no
static holds (ADR-0011). The bound on a top-level instruction's data rests on `Bank::verify_transaction`'s bound on a
transaction's size. `may_give` allows inputs that no validator gives too, such as flags that no message or caller could give;
that makes proofs harder, not guarantees false.

The signatures' facts show what the patched generated logic gives a crate, on the copy (T1), and `theory/fits` proves
that each fits its row (T2, of the rows). That `exit` stops a program on Solana rests on ADR-0005's choice that the
backend compiles it to `abort`, and no backend does yet (T0). A crate cannot yet use `invoke` in a proof: that needs a
lemma that the list it passes is the layout's, of at most 1,024 statics apart from it, whose whole share it holds.

The rows are tier T0: AnTT checks their form, the facts pin what they send and allow on hand-built calls, and for each
row a kept set of replies that no validator gives is refused, each with its source. Nothing yet judges a row against
the syscall and instruction vectors (ADR-0010), which would show a row stricter than Agave; a row looser than meant
shows only where a refused reply was kept. The input in `tests/src/Requests.antt` is laid out by hand; that the rows
read the loader's layout as the loader means it is shown on the hand-checked inputs of `tests/src/Layouts.antt`, not
for every input. `EndsByFinish` is a statement that no program meets yet, and RQ-PLAT-011, that every run that succeeds
ends with exactly one finish, has no proof yet.

## Sources

1. `anza-xyz/agave` at tag `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`, its latest release. Its
   `Cargo.toml`, line 499, pins `solana-sbpf` `=0.27.0`.
2. `anza-xyz/sbpf` at tag `v0.27.0`, commit `da5dbc0f016706258c47099faabb92dd10b89c85`, the VM crate of [1].
3. `anza-xyz/rust` at tag `solana-tools-v1.59`, commit `96d65bc2274905d78759be45f7be7389411dfbae`, which
   platform-tools v1.59 builds: `compiler/rustc_target/src/spec/base/sbf_base.rs`.
4. `solana-program-entrypoint` 3.1.1 from crates.io, the version that `Cargo.lock` of [1] pins.
5. `anthropics/rattle` at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`: `rattle/logic/ownership/src/Values.antt`
   and `rattle/logic/descriptions/src/Linking/HostFacts.antt`, besides the files named above.
6. `solana-message` 6.0.0 from crates.io, the version that `Cargo.lock` of [1] pins, with the checksum that it gives.
7. `solana-sdk-ids` 3.1.0 from crates.io, the version that `Cargo.lock` of [1] pins, with the checksum that it gives.
