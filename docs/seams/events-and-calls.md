# Events and call table

Status: Frozen. This document is seam S3, and changes only by an ADR.

A program on Solana acts on the world only through Rattle's system calls, and `spec/solana/src/Table.antt` gives the
row of each that Rattle's `IsVerified` takes as its `system_calls` (ADR-0005, as ADR-0011 and ADR-0014 amend it). The
rows and the modules they read are the definition; this document states what they define, for the library in
`library/svm`, the programs and their claims, and `verify`, which judges the rows against validators. A change to one
is a change to the other, made by an ADR.

## Events

Rattle records each call as an exchange in the program's trace: a request, its name, the arguments it shows and the
bytes of each buffer it sends, and then a reply, the bytes that fill each buffer it fills and its result, a signed
integer. A program's whole effect on Solana is four kinds of event (RQ-PLAT-007):

| Event | Call | What a claim reads of it |
|---|---|---|
| Log | `log` | The bytes sent |
| Return data | `set_return_data`, `get_return_data` | The bytes set; what a later `get_return_data` may read |
| Invoke | `invoke` | The program called, the accounts passed with their flags, the instruction data, and each static of the list as sent and as filled |
| Finish | `finish` | The bytes of each buffer of its list: the final state of the input, under the duty that `finish` puts on the backend and the library |

`report`, Rattle's panic text, and `exit`, which stops the program, are calls with no event of their own.

## The calls

Each row says what the call loads before it reads its operands, what its operands send and fill, which requests it
accepts, whether it ends the program, and which replies it allows. Operands are Rattle values in order: `ptr` a
pointer, `u8`, `u32` and `u64` integers of those widths. A buffer is a pointer and then a `u64` size unless the row says
otherwise. Every row allows at least one reply that fills nothing (`can_answer`): 0, or for `invoke` the error 1, the
result `negsuc 0`.

| Call | Operands | Loads first | Sends | Fills | Arguments shown | Allows |
|---|---|---|---|---|---|---|
| `report` | text | nothing | the text | nothing | its size | 0 |
| `log` | message | nothing | the message | nothing | its size | 0 |
| `set_return_data` | bytes | nothing | the bytes, 1,024 at most, or the request is not accepted | nothing | their size | 0 |
| `get_return_data` | room, then a `ptr` to a 32-byte id | nothing | nothing | the room, then the id | the room's size | the whole size of the return data that the trace fixes, with as much of it as the room holds and the id if any was copied |
| `invoke` | `u32` place, metas, instruction data, seeds, layout, then a `ptr` and a `u64` count of the layout's list of statics that a reply may fill | that list, 16 bytes for each static | the metas, instruction data, seeds and layout, then each static of the list | each static of the list | the place, the four sizes, the count and each static's size | 0 with the write-back below, to a well-formed request; and the error 1 that fills nothing, to any |
| `finish` | `u32` descriptor, `ptr` list, `u64` count | the list, 16 bytes for each buffer | each buffer of the list | nothing | the descriptor, the count and each size | 0 |
| `exit` | `u8` status | nothing | nothing | nothing | the status | none: it ends the program |

A list, as Rattle's `IsList` states it, holds for each buffer a pointer and then a `u64` size, each 8 bytes,
little-endian; a buffer of no bytes has the pointer 0.

**`invoke`'s write-back.** A success answers 0 and changes, in the statics of the list, only the owner, lamports, data
size and data, up to its size when the instruction began, of an account that a meta passes writable, and the data past a
named account's size as sent. A changed size stays within 10,240 bytes more than the size when the instruction began,
`MAX_PERMITTED_DATA_INCREASE`, and within 10,485,760 bytes, `MAX_ACCOUNT_DATA_LEN`. The program called is the key at
the place that the first operand names, read from the request; the row does not test that place.

**Which requests may succeed.** The row allows a success only to a well-formed request, and to any other only the
error 1. A well-formed request passes what Agave checks: each flag 0 or 1, at most 255 metas, at most 10,240 bytes of
instruction data, at most 16 signers, 16 seeds in a set and 32 bytes in a seed. It also has the forms that only the
runtime routine reads, since Agave never sees them: metas in units of 4 bytes, each a place as a little-endian `u16`
and then the writable and signer flags, with each place below the layout's count of places; and seeds exactly in the
flat form, a byte that counts the signers, then for each signer a byte that counts its seeds, and for each seed a byte
that gives its size and then its bytes, with nothing after. If two entries that the metas name show one key, Agave may
take either's account, and the row allows any success.

**What `finish` sends, and the duty it puts on the backend and the library.** The row accepts any list and answers 0:
it cannot tell the layout's list from another, since where the layout lies is the backend's choice. Agave reads the
input back whatever the program sent. So the finish event is the final state of the input only if the program
finishes with exactly the layout's list of the input's statics, the `s` statics from word 2, and nothing stores into
the input or calls after its reply. That is a duty of the backend, which compiles `finish` to no instruction only where
both hold, and of the library, which makes the call (ADR-0005, details section 6, as ADR-0011 amends it). A program
that finished with its own buffers would make a claim about the finish event true while Agave read back the input.

## The layout

The loader gives the program one read-only static, the layout, whose format `spec/solana/src/Layout.antt` defines: the
loader writes it through `layout_of`, and the rows read it at the word indexes there (ADR-0011, as ADR-0014 and
ADR-0017 extend it). Each word is 8 bytes, little-endian. For `s` statics of the input and `p` places:

| Words from | What they hold |
|---|---|
| 0 | `s` |
| 1 | `p` |
| 2 + 2k | the start and size of the input's k-th static |
| 2 + 2s + 7j | for place j: pointers to its entry, key, owner, lamports, data size and data, and its data's size when the instruction began |
| 2 + 2s + 7p | the program's own key, in 4 words, each of 8 of its bytes, least significant first |
| 6 + 2s + 7p | the start and size of the instruction data |
| 8 + 2s + 7p | `f`, the number of statics that a reply may fill |
| 9 + 2s + 7p + 2i | the start and size of the i-th static that a reply may fill |

A program reads its own key and its instruction data only here, as Solana's entrypoint reads them from the end of the
buffer (ADR-0017). The key's words are the loader's copy of the input's key, whose last bytes the statics can split
off. The instruction data always lies in one static: in the aligned layout the last region's words, since the key's
32 bytes follow it, and in the old layout the region's one static. Instruction data of no bytes has the start 0.

The statics that a reply may fill are every buffer static and the data of every account passed writable, in the
order of the input's statics. The data of an account passed read-only is not among them (ADR-0014). A static of no
bytes has the start 0 in both lists; a place's data pointer still names it. `invoke`'s list is the last `2f` words, and
`finish`'s list the words from 2. The input has at most 4n + 4 statics for n places, and n is 255 at most, so a list
holds 1,024 statics at most, which Rattle's list signatures require (ADR-0014, details section 3; read from the loader,
not proved).

The runtime routine that carries `invoke` to Agave's `sol_invoke_signed_c` finds each account through the layout and
builds Agave's metas, seeds and account infos from the forms above, which Agave never sees. Seam S4 must therefore have
it fail the instruction, before Agave runs, for each of these:

- a layout or a list that is not the loader's;
- a callee's place, or a meta's place, at or past the layout's count of places;
- metas not in units of 4 bytes;
- seeds not exactly in the flat form.

Failing the instruction is no reply: the run ends at the request, a prefix of a run that the model allows. To each of
these the row allows only the error, but for the callee's place, which it does not test: a request with a callee's
place past the layout's gets every success that the write-back allows.

## Which statics a program may write

Every static that a reply may fill is writable to Rattle, the data of an account passed writable among them, and the
rest of the input is read-only. Agave maps an account's data writable only when the program can change it: passed
writable, and owned by the program (`can_data_be_changed`). So a store into the data of an account passed writable
that the program does not own is allowed by the model and fails the instruction on Agave. The library's safe interface
never makes one (RQ-PLAT-031); no claim says that a proved program never faults.

## Signatures

A crate assumes of each call the signature that `spec/solana/signatures/src/Signatures.antt` gives, which the patched
copy of Rattle holds, and `theory/fits` proves that each fits its row. A crate holds, for each buffer that a call sends,
some share of its bytes, and for each that it fills, the whole share.

| Call | Signature | Shares a crate holds |
|---|---|---|
| `report` | `returns_count [ sends_bytes ]` | some share of the text |
| `log` | `returns_number [ sends_bytes ] (λ _. true) (some 1)` | some share of the message |
| `set_return_data` | `returns_number [ starts_as is_short_return, sends_bytes ] (λ _. true) (some 1)` | some share of the bytes, which it shows are 1,024 at most |
| `get_return_data` | `returns_word [ fills_bytes, fills_struct 32 ] (λ _. true)` | the whole room and the whole id |
| `invoke` | `updates_list [ takes_u32, sends_bytes, sends_bytes, sends_bytes, sends_bytes ] (λ _. true) (some 1)` | some share of the metas, data, seeds and layout, and the whole of each static of the list |
| `finish` | `takes_buffers false at_cursor` | some share of the list and of each static it names |
| `exit` | `stops_program` | none |

`updates_list` is the shape that patch 0002 adds to Rattle's `CallSignature` (ADR-0014). Its list holds 1,024 buffers
at most, apart from the list itself.

## How a claim reads the events

- The program called by an `invoke` is `callee_of`, the key at its place, as the request sends the statics.
- An account passed read-only keeps its data, which no call fills: a claim reads it from the input.
- The return data that `get_return_data` reads is fixed by the trace: none at the start, the bytes of the last
  `set_return_data`, or anything once an `invoke` has replied.
- The finish event is the final state of the input only under the duty that `finish` puts on the backend and the
  library, above.
- `EndsByFinish`, in `spec/solana/src/Finishing.antt`: the program asks nothing once a `finish` has replied, a run
  that succeeds ends with a `finish`, and a run that fails has none. Every claim on Solana must imply it.

## Where the rows are looser or stricter than Agave

This list stands in for ADR-0005, details section 5, for the rows as they are now. Looser means that a row allows what
Agave never does: every claim stays true of Agave, but no reader may take a claim to say more. Stricter means that the
model refuses, or leaves undefined, what Agave allows: a proved program cannot do it. Lines are of Agave v4.5.0:
`cpi.rs`, `invoke_context.rs`, `serialization.rs` and `vm.rs` in `program-runtime/src`, and `transaction.rs` in
`transaction-context/src`. Reading cannot show either list complete; the conformance vectors find the rest, each a
nonconformance.

| Looser | Agave |
|---|---|
| `invoke` may answer the error 1 with nothing filled, to any request | Never returns an error to the caller: it fails the instruction (`cpi.rs`, lines 1044 and 1045; `vm.rs`, lines 478 to 482) |
| A writable account's owner, lamports, size and data may change in any way within its room and 10 MiB | The callee's runtime refuses changes it has no right to, and any change of the lamports' sum (ADR-0005, details section 5) |
| A named account's data past its size as sent may take any bytes | Zeroes it, or maps the callee's buffer in (`cpi.rs`, lines 1069 to 1090, 1294 to 1311 and 1426 to 1431) |
| An executable account that a meta makes writable may change | Skips it (`cpi.rs`, lines 1202 to 1209) |
| `invoke` may succeed where Agave refuses it: reentrancy, depth, trace length, privilege escalation (a meta that makes writable or a signer an account that the caller holds read-only or unsigned), an unknown or refused program, seeds that derive no address, a callee that fails, compute units, and a caller whose accounts changed in ways that Agave refuses as the call starts | `invoke_context.rs`, lines 251 to 269 and 363 to 376; `transaction.rs`, lines 550, 551, 562 to 582 and 602 to 604; `cpi.rs`, lines 238 to 261, 770, 771, 994 and 1286 to 1336 |
| `invoke` may succeed in any way when two named entries show one key | May fail its pointer checks, or take the first account with that key (`cpi.rs`, lines 488 to 514, 1209 and 1210; `invoke_context.rs`, lines 413 to 424) |
| `invoke` with a callee's place past the layout's, or with a list or layout that is not the loader's, gets the replies that any other request gets | Never sees it: the runtime routine fails the instruction (The layout, above) |
| `finish` accepts any list, and always answers 0 | Reads back the input whatever was sent, and may still fail the instruction (`vm.rs`, line 509; `serialization.rs`, lines 633 to 719); the duty of the backend and the library covers the list |
| `log` answers 0 for bytes that aren't UTF-8 | Fails the instruction (`syscalls/src/lib.rs`, lines 568 to 571) |
| `get_return_data` may answer 0 with nothing filled whatever the trace fixes, and any bytes once an `invoke` has replied | Answers the return data that is there (`syscalls/src/lib.rs`, lines 2145 to 2189) |
| `get_return_data`'s id may be any 32 bytes | Writes the id of the program that set the data (`syscalls/src/lib.rs`, lines 2176 to 2184) |
| A store into the data of an account passed writable that the program does not own is defined | Maps that data read-only, so the instruction fails (`serialization.rs`, lines 59 and 60; ADR-0014) |
| The program may go on at any instruction | Stops it when its compute units run out, and with `virtual_address_space_adjustments` when it reads or writes past an account's data (`vm.rs`, lines 395 to 476) |

| Stricter | Agave |
|---|---|
| A store past an account's data as the instruction began is undefined, so a program that grows an account cannot be proved | Lets the program use the room after the data (ADR-0011) |
| More than 1,024 bytes of return data is not accepted, so the call is undefined | Fails the instruction (`syscalls/src/lib.rs`, lines 2122 and 2123) |
| A pointer kept in the input loses its provenance at each `invoke` reply, so the program cannot use it after the call | Keeps the bytes as they were (Rattle, `logic/semantics/machine/src/World.antt`, line 204) |
| Accounts are named by place, only the statics of the list are passed, and the runtime routine builds the account infos | A program may hand Agave account infos of its own (`cpi.rs`, lines 361 to 564) |
| A success ends with one `finish`, and `main` returns a `u8` | Any 64-bit status other than 0 is an error code (`vm.rs`, lines 391 to 394) |

## What each row stands for in Agave

| Call | Agave | Source |
|---|---|---|
| `report` | `sol_log_`, or nothing; never `sol_panic_`, which fails the instruction | `syscalls/src/lib.rs`, lines 369 and 715 to 737 |
| `log` | `sol_log_` | `syscalls/src/lib.rs`, line 369; `syscalls/src/logging.rs`, lines 5 to 37 |
| `set_return_data` | `sol_set_return_data` | `syscalls/src/lib.rs`, lines 446 and 2101 to 2141 |
| `get_return_data` | `sol_get_return_data` | `syscalls/src/lib.rs`, lines 447 and 2143 to 2190 |
| `invoke` | `sol_invoke_signed_c`, through the runtime routine | `syscalls/src/lib.rs`, line 450; `program-runtime/src/cpi.rs` |
| `finish` | no instruction: Agave reads the input back once the program returns | `program-runtime/src/vm.rs`, lines 507 to 510 |
| `exit` | `abort` for `exit(n)` with n not 0, which fails the instruction (ADR-0005) | `syscalls/src/lib.rs`, lines 363 and 696 to 713 |

## Examples

These are the calls of `spec/solana/tests/src/Requests.antt`, whose facts the model checks. The input has three
places: 0, a writable signer; 1, passed writable; 2, the program, passed read-only. Their entries lie in one static
at 1000 of 264 bytes, and their data in statics at 2000, 3000 and 4000 of 4, 4 and 2 bytes. Addresses are made up.

`invoke` of the program at place 2, with place 0 writable and a signer and place 1 read-only:

| Operand | Value | Bytes there |
|---|---|---|
| place | `u32` 2 | |
| metas | `ptr` 5000, size 8 | `00 00 01 01 01 00 00 00` |
| instruction data | `ptr` 6000, size 1 | `09` |
| seeds | `ptr` 7000, size 1 | `00`, no signers |
| layout | `ptr` 8000, size 352 | the 44 words `4 3 1000 264 2000 4 3000 4 4000 2`, then places 0 to 2: `1000 1008 1040 1072 1080 2000 4`, `1088 1096 1128 1160 1168 3000 4`, `1176 1184 1216 1248 1256 4000 2`, then the program's key, `03` in each byte, as `217020518514230019` four times, then no instruction data, `0 0`, then `3 1000 264 2000 4 3000 4` |
| list | `ptr` 8304, count 3 | the last 6 words of the layout |

The request shows the arguments `2 8 1 1 352 3 264 4 4`, and sends the four buffers and then the statics at 1000, 2000
and 3000, which it fills. A reply in which the callee moved a lamport to place 0 and set its data's last byte to 99
fills them with the entries with byte 72 changed from 5 to 6, `0a 0b 0c 63`, and `14 15 16 17` unchanged, and answers
0. The same reply with a byte of place 0's key changed, or with place 1's data changed, is not allowed; the error 1
with nothing filled is.

`log` of `hi`: the operands `ptr` 5000 and `u64` 2, the request sends `68 69` and shows `2`, and the reply answers 0.

`set_return_data` of `01 02 03`, then `get_return_data` into a room of 2 bytes at 5000 and an id at 6000: the second
request shows `2` and is answered 3, the whole size, filling the room with `01 02` and the id with the 32 bytes of the
program that set it.

`finish` with the descriptor 0 and a list of 4 at 9000 that names the four statics of the input: the request shows
`0 4 264 4 4 2` and sends them; the reply answers 0.

`exit` with the status 1: the request shows `1`, and the program ends.

## Sources

- ADR-0005, ADR-0011, ADR-0014 and ADR-0017.
- `solana-program-entrypoint` 3.1.1 from crates.io, the version that Agave's `Cargo.lock` pins: `src/lib.rs`, lines
  384 to 392 and 493 to 498 (a program reads its instruction data and its own key from the end of its input).
- `anza-xyz/agave` at tag `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`: the files named above;
  `transaction-context/src/lib.rs`, line 19, and `transaction-context/src/transaction_accounts.rs`, lines 348 to 355
  (`MAX_ACCOUNT_DATA_LEN`); `program-runtime/src/serialization.rs`, lines 59 and 60 (`can_data_be_changed`);
  `program-runtime/src/cpi.rs`, lines 1038, 1039, 1057 and 1250 (an account is written back only if the callee's
  instruction passes it writable).
- Rattle at the pinned commit, `rattle/logic/specs/src/SystemCalls.antt`: `IsList`, lines 334 to 341, and the list of
  at most 1,024 buffers, line 490; `rattle/logic/sep/src/State/Buffers.antt`, lines 151 to 158 (a sent buffer needs
  some share, a filled one the whole); `rattle/logic/semantics/denotation/src/Platform.antt`, lines 55 to 69 (a row).
