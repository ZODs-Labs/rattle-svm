# Conformance vectors

Our model of Solana must allow everything a real validator does (RQ-VER-023). The conformance vectors are how we
ask what a real validator does. Each vector is one recorded case: an input, and the result that both Agave and
Firedancer must produce for it. This page says which vectors we use, at which commit, under which licence, what
they hold, and which of them the next two milestones need.

## Fetching them

```sh
RATTLE_SVM_VECTORS=/a/folder/outside/every/repository verify/vectors/fetch
```

`verify/vectors/fetch` reads `verify/vectors/pins`, one line per repository: a name, a URL, a commit and a tree
hash. For each line it fetches that one commit into `$RATTLE_SVM_VECTORS/<name>`, or reuses the checkout already
there, and prints `verified <name> <commit> <folder>`. It refuses, and exits 1 (RQ-VER-024):

- a checkout whose commit is not the pinned one, or a commit the remote does not have;
- a checkout whose tree hash is not the pinned one, including a file changed or added, a folder added or an
  executable bit changed after the fetch;
- a link or special file in the checkout, or a name with a character outside `A-Z a-z 0-9 . _ + = @ -`;
- a destination that is unset, relative, contains `.` or `..`, is a file, or lies inside a git repository, which
  it judges from the real path, so a link into a repository is refused too;
- a malformed pins file.

A fetch that fails leaves nothing in the destination. A checkout that no longer matches its pin is never deleted:
the message says to remove it and run the fetch again. Submodules are not fetched.

The fetch runs git without the caller's global and system configuration, attributes files, templates or hooks, and
without a graft file: `GIT_GRAFT_FILE` is `/dev/null`, since with it unset git reads a checkout's `.git/info/grafts`,
which can give a commit other parents than it holds. The tests show four hostile setups leaving a fetch unchanged: a
`~/.gitconfig` that forbids `file://` URLs, turns on `core.autocrlf` and names a hooks folder with a `post-checkout`
hook; a `$XDG_CONFIG_HOME/git/attributes` of `* text eol=crlf`; a `GIT_TEMPLATE_DIR` with a `post-checkout` hook and
`core.autocrlf`; and a checkout being reused whose `.git/info/grafts` holds a line that git cannot parse, of which
git then prints nothing. The system-wide attributes file is skipped too (`GIT_ATTR_NOSYSTEM`), and hooks are pointed
at `/dev/null`, but no test plants either, since the other settings already shut those doors.

**The tree hash** is the SHA-256 of a list with one line per regular file and per folder below the checkout, `.git`
excluded, sorted bytewise by path, each line ended by a newline. A file's line is `100755` if its owner may execute
it and `100644` if not, a space, the file's SHA-256 in lowercase hex, a space, `./` and the path. A folder's line
is `040000 - ./` and the path. It is computed from the files on disk, which are what a reader reads. The pinned
values were computed independently from git's objects (each blob's mode and content from `git ls-tree -r` and
`git cat-file --batch`, each folder from the paths, a submodule as an empty folder), and the fetch agrees with them.

`verify/vectors/test-fetch` tests every refusal above against throwaway local repositories, without the network.

## Pins and licences

| Name | Repository | Commit | Tree hash | Licence |
|---|---|---|---|---|
| `test-vectors` | `firedancer-io/test-vectors` | `6255a657ab11f9ccdebd12888b14583be3621605` | `2fc8ace1…fb7ae2` | None shown |
| `protosol` | `firedancer-io/protosol` | `6b7c57d4dda4f0f54a1309878d8224df06e1ebab` | `62e0070f…0f22e6` | Apache-2.0 |

`verify/vectors/pins` holds the full hashes.

- **test-vectors** has no licence file at its pinned commit: its top level holds `.gitattributes`, `.github`,
  `.gitignore`, `README.md`, `edge`, `scripts` and `stable`, and GitHub's API reports no licence for the
  repository. So we fetch it outside our repository, read it there, and never commit or publish any of it.
- **protosol** holds the Protobuf schema of the vectors. Its `LICENSE` at the pinned commit applies the Apache
  License 2.0, "Copyright 2022 Firedancer Contributors", to all its contents unless noted otherwise. It names
  `NOTICES` and `CONTRIBUTORS` files that are not in the tree at that commit. Apache-2.0 allows our use. Copying
  the schema into this repository would need the licence and its notices kept with it (section 4 of the licence).
  We pin tag `v19.0.0`, which is the commit above, because test-vectors names that release in
  `scripts/PROTOSOL_VERSION` as the schema of its vectors.

## What the vectors hold

Each vector is one `.fix` file holding one Protobuf message: `metadata` (the harness entry point's name), `input`
and `output`, the expected result. Vectors in `stable/<harness>/fixtures/` must be passed by both clients; vectors
in `edge/<feature>/<harness>/fixtures/` need not be (test-vectors `README.md`, sections Overview and Layout).
Messages live in package `org.solana.sealevel.v1`, in protosol's `proto/`.

| Harness | Message (file) | Input | Expected result | stable | edge |
|---|---|---|---|---|---|
| `instr` | `InstrFixture` (`instr.proto`) | One instruction: program, accounts, instruction accounts, data, compute units, features | Result, custom error, changed accounts, compute units left | 47,073 | 0 |
| `syscall` | `SyscallFixture` (`vm.proto`) | VM registers and memory, an instruction context, one system call | Error, registers, compute units, hashes of heap, stack and input regions | 7,576 | 0 |
| `vm_serialization` | `VMSerializationFixture` (`vm_serialization.proto`) | An instruction context | The program's input regions and account addresses; a hash of the serialized bytes | 1,000 | 0 |
| `elf_loader` | `ELFLoaderFixture` (`elf.proto`) | ELF bytes, features, whether deploy checks apply | Error, text offset and length, entry point, hashes of read-only data and call targets | 1,955 | 0 |
| `txn` | `TxnFixture` (`txn.proto`) | A sanitized transaction, its accounts, bank fields | Status, errors, fees, compute units, changed and rolled-back accounts | 7,594 | 9 |
| `block` | `BlockFixture` (`block.proto`) | A block and its bank | Error, bank hash, capitalization, costs, leader schedule, stake | 570 | 0 |
| `cost` | `CostFixture` (`cost.proto`) | A transaction, features, cost mode | Its cost, part by part | 1,003 | 0 |
| `shred` | `ShredParseFixture` (`shred.proto`) | Shreds, root slot, shred version, features | Which shreds, FEC sets and block parse | 1,008 | 0 |
| `gossip` | `GossipFixture` (`gossip.proto`) | A gossip message's bytes | Whether it is valid, and the decoded message | 4,709 | 307 |

The counts come from:

```sh
(cd "$RATTLE_SVM_VECTORS/test-vectors" && find stable edge -name '*.fix') | sed 's|/fixtures/.*||' | sort | uniq -c
```

`instr` and `syscall` are further split by folder under `fixtures/`, such as `instr/fixtures/vm-programs` (3,401),
`instr/fixtures/bpf-loader-v3` (2,850), `syscall/fixtures/cpi` (1,073) and `syscall/fixtures/log` (41):

```sh
(cd "$RATTLE_SVM_VECTORS/test-vectors" && find stable/instr stable/syscall -name '*.fix') | sed 's|/[^/]*$||' | sort | uniq -c
```

Hashes in the expected results are 8-byte XXH64 with seed 0, as protosol's comments say for account data and
return data. The serialization harness hashes with Firedancer's `fd_hash`
(`src/flamenco/runtime/tests/fd_vm_harness.c`, line 393, at Firedancer commit
`c1c84d9128907024a4fa3554debe7f1c72121029`), which `src/util/fd_hash.c` at that commit implements as xxHash r39,
the 64-bit XXH64.

## Serialization vectors

Serialization is how the loader hands a program its input: the accounts and the instruction data, laid out in
the VM's input region. Only the `vm_serialization` harness records it directly. `instr` vectors that run a
program go through it too, but record only the program's end result.

### Counts

Decode every vector once, with `protoc` (libprotoc 37.0 was used):

```sh
V=$RATTLE_SVM_VECTORS
for f in "$V"/test-vectors/stable/vm_serialization/fixtures/*.fix; do
  echo "case ${f##*/}"
  protoc --decode=org.solana.sealevel.v1.VMSerializationFixture -I "$V/protosol/proto" \
    "$V/protosol/proto/vm_serialization.proto" <"$f" || echo UNDECODABLE
done >serialization.txt
```

| Count | What | Command on `serialization.txt` |
|---|---|---|
| 1,000 | Vectors, all in `stable/`; none in `edge/` | `grep -c '^case '` |
| 0 | Vectors that protoc cannot decode | `grep -c UNDECODABLE` |
| 0 | Vectors whose serialization fails (`has_error`) | `grep -c '^  has_error: true'` |
| 1,000 | With `virtual_address_space_adjustments` on | `grep -c '^    features: 14857268639314979073$'` |
| 1,000 | With `account_data_direct_mapping` on | `grep -c '^    features: 3847089712262519209$'` |
| 518 | With `direct_account_pointers_in_program_input` on | `grep -c '^    features: 4838591498929587212$'` |
| 326 | Program owned by `BPFLoader1111111111111111111111111111111111` | the script below |
| 318 | Program owned by `BPFLoader2111111111111111111111111111111111` | the script below |
| 356 | Program owned by `BPFLoaderUpgradeab1e11111111111111111111111` | the script below |
| 537 | With an account passed twice to the instruction | the script below |
| 324 | Passing the invoked program's own account as writable | the script below |

A feature appears in `features` as the first 8 bytes of its ID, read as a little-endian integer (protosol
`context.proto`, message `FeatureSet`). The three IDs are `7VgiehxNxu53KdxgLspGQY8myE6f7UokaWa4jsGcaSz`,
`CR3dVN2Yoo95Y96kLSTaziWDAQT2MNEpiWh5cqVq2pNE` and `ptr9umikaeAS7ZBBp2fsfRhie16F1V2jCKA2y6gXNAK`, from Agave
`feature-set/src/lib.rs`. The script prints, for each vector, the program account's owner as protoc escapes it,
whether an instruction account repeats, and whether the program's own account is passed writable:

```sh
awk '
function report(  p, k, j, dup, writable, seen) {
  if (!name) return
  for (k = na; k >= 1; k--) if (addr[k] == pid) p = k
  dup = "no-duplicate"; writable = "program-not-writable"
  for (j = 1; j <= ni; j++) {
    if (ix[j] in seen) dup = "duplicate"
    seen[ix[j]] = 1
    if (ix[j] == p - 1 && w[j]) writable = "program-passed-writable"
  }
  print owner[p], dup, writable
}
/^case / { report(); name = $2; na = 0; ni = 0; pid = ""; split("", addr); split("", owner) }
/^[a-z]+ \{/ { section = $1 }
/^  [a-z_]+ \{/ { block = $1; if (section == "input" && block == "accounts") na++
                   if (section == "input" && block == "instr_accounts") { ni++; ix[ni] = 0; w[ni] = 0 } }
section == "input" && /^  program_id: / { pid = substr($0, 15) }
section == "input" && block == "accounts" && /^    address: / { addr[na] = substr($0, 14) }
section == "input" && block == "accounts" && /^    owner: / { owner[na] = substr($0, 12) }
section == "input" && block == "instr_accounts" && /^    index: / { ix[ni] = $2 }
section == "input" && block == "instr_accounts" && /^    is_writable: true$/ { w[ni] = 1 }
END { report() }' serialization.txt >cases.txt
cut -d' ' -f1 cases.txt | sort | uniq -c
cut -d' ' -f2- cases.txt | sort | uniq -c
```

The owners print as escaped bytes. Encoded in base58, `\002\250\366\221N\210\241k\275#…` is the first loader
above, `…\241n9Z…` the second and `…\241\260\342…` the third.

### What a serialization vector checks

The input is an `InstrContext`: the program ID, the transaction's accounts, the instruction's accounts as indexes
into them with signer and writable flags, the instruction data and the active features. The expected result is
the list of input regions (VM address, size, writable), and for each instruction account the VM addresses of its
key, lamports, owner and data and its original data length, and the XXH64 of the serialized buffer. The buffer
is Agave's `parameter_bytes`: with `account_data_direct_mapping` on, account data is not in it but in regions of
its own. Registers are not recorded, so `pass_input_metadata_in_vm_r3_r5` is not checked by these vectors.

Two rules decide the flags that get serialized, and neither is in `serialization.rs`:

- Duplicate instruction accounts share one set of flags: each is the OR over every occurrence (Agave
  `transaction-context/src/transaction.rs`, lines 436 to 467).
- The invoked program's own account is serialized read-only even when the instruction passes it writable, unless
  the upgradeable loader is among the accounts. Firedancer's harness applies this rule when it builds the
  instruction, next to its note that Agave compiles the instruction into a message and ORs the flags of
  duplicates (Firedancer `src/flamenco/runtime/tests/fd_instr_harness.c`, lines 312 to 345, at the commit above).
  The message is where Agave's rule lives: `solana-message` 6.0.0, the version in Agave v4.5.0's `Cargo.lock`
  (SHA-256 `e850dc12128011de32eaee7628faf59d94d6366ffa25a986714d8449eed65ac5`), makes an account writable only if
  `is_program_id_write_demoted` is false, that is, unless it is called as a program and no account is the
  upgradeable loader (`src/lib.rs`, lines 225 to 251 and 258 to 268). It also demotes reserved
  addresses (`is_account_maybe_reserved`, line 214); whether any vector needs that is not known. Without this
  rule, the 324 vectors that pass the program writable no longer lay out as Agave's source says (T1, by the
  reader below). A model that copies the instruction's flag would be wrong here.

No vector at the pin needs the first rule: with or without it, all 1,000 lay out the same, because no vector
passes one account twice with different flags (T1, by the reader below).

### Three vectors checked by hand

Sources, all at pinned versions: Agave v4.5.0 (`889c59a6add6f8f9ee10aa604d8efd93cd788353`),
`program-runtime/src/serialization.rs`, named below by line; Agave's `program-runtime/src/vm.rs`, lines 204 to
226, which reads the three features and calls `serialize_parameters`; and three crates at the versions in Agave's
`Cargo.lock`, which give `MM_INPUT_START` = 4 × 2^32 = 0x4_0000_0000 (`solana-sbpf` 0.27.0, `src/ebpf.rs`, lines 41
and 51), `MAX_PERMITTED_DATA_INCREASE` = 10,240 (`solana-account-info` 3.1.1, `src/lib.rs`, line 23),
`BPF_ALIGN_OF_U128` = 8 and `NON_DUP_MARKER` = 0xff (`solana-program-entrypoint` 3.1.1, `src/lib.rs`, lines 380 and
42).

How the addresses come out, in every vector here, since both address-space features are on:

- `serialize_parameters` picks the old layout for programs owned by `BPFLoader1111…` and the aligned layout for
  the others (lines 271 to 272 and 294 to 322).
- `write` and `write_all` return `vaddr + buffer length - region_start` (lines 111 to 144).
- `write_account` closes the current region (`push_region`, lines 210 to 217), maps the account's data as a region
  of its own, writable only if the account can be changed, and reserves 10,240 more bytes of address space after
  it in the aligned layout (lines 146 to 208). In the aligned layout it then writes 8 zero bytes and starts the
  next region `data length mod 8` bytes into them, or after all 8 when that is 0 (lines 189 to 205), so the next
  field is 8-aligned.
- `finish` closes the last region (lines 219 to 223).

Every instruction account below is read-only, so its data region is read-only too (`can_data_be_changed`, Agave
`transaction-context/src/instruction_accounts.rs`, lines 345 to 355).
The addresses are offsets from 0x4_0000_0000; the vectors print them in decimal.

**1. `e0a7177cffa918b6b5cc68c17ff4810734c0b663_1637775.fix`.** Aligned layout (program owned by `BPFLoader2111…`),
one read-only account with 5 bytes of data, 36 bytes of instruction data, no account pointers. Lines 568 to 602:

| Field | Buffer offset | VM address | Vector |
|---|---|---|---|
| Account count, marker, flags, 4 bytes of padding | 0 to 15 | | |
| Key | 16 | +16 | `vm_key_addr` 17179869200 |
| Owner | 48 | +48 | `vm_owner_addr` 17179869232 |
| Lamports | 80 | +80 | `vm_lamports_addr` 17179869264 |
| Data length; region 1 closes at 96 bytes | 88 | +88 | region +0, 96 bytes, writable |
| Data, its own region of 5 bytes | | +96 | `vm_data_addr` 17179869280; region 5 bytes, read-only |
| 8 zero bytes; region 3 starts 5 bytes in | 96 to 103 | +96 + 5 + 10,240 = +10,341 | region 17179879525 |
| Rent epoch | 104 | +10,344 | |
| Instruction data length, 36 bytes of data, program ID | 112 to 187 | | region 3 is 188 - 101 = 87 bytes |

**2. `f3f044b187c2482a1f5b5b22db02d55686140c64_1637775.fix`.** Old layout (program owned by `BPFLoader1111…`), one
read-only account with 129 bytes of data, 582 bytes of instruction data. Lines 405 to 438, with no padding and no
reserve:

| Field | Buffer offset | VM address | Vector |
|---|---|---|---|
| Account count, marker, signer, writable | 0 to 10 | | |
| Key | 11 | +11 | `vm_key_addr` 17179869195 |
| Lamports | 43 | +43 | `vm_lamports_addr` 17179869227 |
| Data length; region 1 closes at 59 bytes | 51 | +51 | region +0, 59 bytes, writable |
| Data, its own region of 129 bytes | | +59 | `vm_data_addr` 17179869243; region 129 bytes, read-only |
| Owner; region 3 starts here | 59 | +59 + 129 = +188 | `vm_owner_addr` 17179869372; region 17179869372 |
| Executable, rent epoch, instruction data length, 582 bytes of data, program ID | 91 to 721 | | region 3 is 722 - 59 = 663 bytes |

**3. `7627b3821c3e6156722058bdc79c8db61161f0f8_1637775.fix`.** Aligned layout (program owned by
`BPFLoaderUpgradeab1e…`), two read-only accounts with 39 and 36 bytes of data (the second is the program's own
account), 110 bytes of instruction data, and account pointers on (`direct_account_pointers_in_program_input`):

| Field | Buffer offset | VM address | Vector |
|---|---|---|---|
| First account, as in vector 1 | 0 to 95 | +16, +48, +80 | 17179869200, 17179869232, 17179869264; region +0, 96 bytes |
| Its data, 39 bytes | | +96 | 17179869280; region 39 bytes, read-only |
| 8 zero bytes; the next region starts 7 bytes in | 96 to 103 | +96 + 39 + 10,240 = +10,375 | region 17179879559 |
| Rent epoch | 104 | +10,376 | |
| Second account's marker, flags, padding | 112 to 119 | +10,384 | |
| Key, owner, lamports | 120, 152, 184 | +10,392, +10,424, +10,456 | 17179879576, 17179879608, 17179879640 |
| Data length; the region closes at 200 bytes | 192 | +10,464 | region 200 - 103 = 97 bytes, writable |
| Its data, 36 bytes | | +10,472 | 17179879656; region 36 bytes, read-only |
| 8 zero bytes; the last region starts 4 bytes in | 200 to 207 | +10,472 + 36 + 10,240 = +20,748 | region 17179889932 |
| Rent epoch, instruction data length, 110 bytes of data, program ID | 208 to 365 | | |
| 2 bytes of padding to 8, then the two accounts' addresses, +8 and +10,384 | 366 to 383 | | lines 550 to 557 and 603 to 621; last region 384 - 204 = 180 bytes |

In all three, the buffer built this way, all 188, 722 and 384 bytes of it, has the XXH64 the vector records
(0x6c061e8c2dde5136, 0x21c5f5afedae1d5e and 0x8b85c54d1405ed3c), so the field values match too, not only the
addresses. The reader in `verify/vectors` builds the same layout from Agave's source for every vector, and with both
flag rules all 1,000 agree with their regions, addresses and hash (T1):

```sh
cd verify && cargo run --locked -p vectors --bin read-vectors -- \
  "$RATTLE_SVM_VECTORS/test-vectors/stable/vm_serialization/fixtures"
```

It prints `laid out as Agave's source says, with both flag rules: 1000`, `… without ORing a repeated account's
flags: 1000`, `… without demoting the program's own account: 676` and `… with neither flag rule: 676`, and the
counts of the table above, which agree with the commands there.

## What we will need

- **The platform model (next milestone).** `vm_serialization`, all 1,000, for the loader that hands a program its
  input. `syscall` for the call table and the three events: `log`, `log_64`, `log_data`, `log_pubkey` and
  `log_compute_units` for `log`, `cpi` for `invoke`, and `abort`, `panic`, `set_return_data`, `get_return_data`,
  the memory calls (`memcpy`, `memmove`, `memset`, `memcmp`) and the program-address calls for the rest of the
  call table we model. `instr/fixtures/vm-programs` and `instr/fixtures/bpf-loader*` for `commit`: the final
  accounts and result of a whole instruction.
- **The backend (the milestone after).** `elf_loader`, all 1,955, for which ELF files the loader accepts and where
  it starts them, since our output must load. `instr/fixtures/vm-programs` again, to run built programs end to end.
- **Not needed for either:** `block`, `cost`, `shred`, `gossip`, `txn`, and the `instr` folders for native programs
  (`system`, `vote`, `precompile`, `compute-budget`, `zk_sdk`). `txn` may be needed later, for rules that hold
  across transactions.

`read-vectors`, in `verify/vectors`, reads every serialization vector, or refuses it with a stated reason, and prints
these counts (RQ-VER-025). It also refuses a vector that the case format cannot state (`docs/seams/cases.md`): one with
`virtual_address_space_adjustments` or `account_data_direct_mapping` off, and one whose file name, less `.fix`, holds a
character other than ASCII letters, digits and `_`. At the pin it reads all 1,000 and refuses none.

`toolchain/check-vectors` writes each vector that the reader reads as a case (`docs/seams/cases.md`), checks the model
on it with AnTT, and fails unless the reader's counts are those of
`verify/vectors/tests/golden/stable-vm-serialization.txt` and AnTT refuses exactly the claims that
`verify/vectors/known-refusals` lists. `toolchain/README.md`, Conformance, says how. The cases copy the vectors' data, so they are written outside every repository and removed after the run.
In each of its four runs AnTT admitted every claim of all 1,000 cases and refused none: the loader allows each input,
gives its hash, regions and field addresses, and maps each account's own bytes, and refuses each loader twin, and each
comparator refuses its twin (T1). In the last two the slow kernel rechecked the whole cache, those claims among it,
found no item resting on an axiom, and the command passed (`toolchain/README.md`, Conformance, The runs).
