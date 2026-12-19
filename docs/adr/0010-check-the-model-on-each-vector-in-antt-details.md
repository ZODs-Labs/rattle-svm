# ADR-0010 details: checking a model against the vectors, measured

Worked material for [ADR-0010](0010-check-the-model-on-each-vector-in-antt.md). Sources:

- Rattle at `3237c1496bb7566637d2bacf51c67d8c984d4e56`, and the AnTT that `toolchain/build-antt` builds from it, whose
  programs `toolchain/antt.sha256` pins for `linux/arm64`.
- The vectors at the commits of `verify/vectors/pins`: `firedancer-io/test-vectors` at
  `6255a657ab11f9ccdebd12888b14583be3621605` and `firedancer-io/protosol` at `6b7c57d4dda4f0f54a1309878d8224df06e1ebab`,
  decoded with libprotoc 37.0, as `docs/vectors.md` does.
- Agave v4.5.0 (`889c59a6add6f8f9ee10aa604d8efd93cd788353`), `program-runtime/src/serialization.rs`, for the layout,
  as `docs/vectors.md` and `verify/vectors/src/rebuild.rs` read it.

## The experiment

A toy loader, written in AnTT for this measure and listed below, has a `may_give` with six checks (keys of 32
bytes, balances below 2^64, account data up to 10 MiB, at most 255 instruction accounts, each naming an account, and
the program's account present), a `serialize` that builds the buffer that a serialization vector hashes (both
layouts, the OR of a repeated account's flags, the program's own account demoted, the account pointers at the end),
and XXH64. It is not our model: it has no Rattle `Static`, no target and no regions. It shows what the claims cost and
what a refusal looks like.

A script, also listed below, decodes one vector with `protoc` and prints one module: the vector's input as AnTT data
(every account of the vector, with its data as a list of bytes), the recorded hash, and two claims, each proved by
`refl`:

```antt
pub allows : may_give case.input ≡ true
allows = refl

pub hashes : xxh64 (serialize case.input) ≡ case.buffer_xxh64
hashes = refl
```

The generated modules copy the vectors' data, which `docs/vectors.md` says we never commit or publish, so they were
written outside every repository and are not kept. Each
set is an AnTT project that mounts AnTT's `std` and `native` and the toy, and has one module per vector, named `V`
and the first 12 hex digits of the vector's file name:

| Set | Vectors |
|---|---|
| one | `e0a7177cffa918b6b5cc68c17ff4810734c0b663_1637775.fix`, the first one that `docs/vectors.md` checks by hand. Its module also claims that the buffer is 188 bytes long, and the set imports the five facts of `HashFacts` |
| ten | The first ten file names in byte order |
| hundred | The first hundred |
| all | All 1,000 |
| big | `fb6407bdb8c23a26ecddcee45c391b3d876b6e2c_1637775.fix`, the largest input, twice: with its data as bytes, and as 64-bit words that `unpack` turns into bytes. Then the three twins below |

## Commands

From a folder `PROJECTS` that holds the toy as `toy/` and each set as `SET/`, with `V=$RATTLE_SVM_VECTORS`,
`PROTOSOL=$V/protosol` and `FIXTURES=$V/test-vectors/stable/vm_serialization/fixtures`:

```sh
# Each module of a set: V is a vector's file name, and M is the letter V and the first 12 characters of it.
python3 -I cases.py module "$FIXTURES" "$PROTOSOL" "$V" "$M" > "PROJECTS/SET/src/$M.antt"
echo "pub mod $M" >> PROJECTS/SET/src/Lib.antt
# The sizes of every vector's input: bytes of keys, owners, data and instruction data.
python3 -I cases.py sizes "$FIXTURES" "$PROTOSOL"
# The check, from this repository's root, under a deadline of 600 s.
RATTLE_DIR=<checkout> TOOLCHAIN_OUT=<build> timeout 600 toolchain/run-antt PROJECTS antt report --no-cache SET > SET.json
```

Each set's `antt-project.json` is `{"name": "SET", "mounts": {"std": "/rattle/antt/lib", "native":
"/rattle/antt/lib/native", "toy": "../toy"}, "native-extensions": ["nat"]}`. The numbers below come from `SET.json`
(`seconds`, `arena`, and the `steps` of the set's own modules), from the `measure:` line that `run-antt` prints, and
from the wall time of the whole command, to the second. Each set was run once.

## Measured

| Set | Cases | Input bytes | AnTT's seconds | Wall | Peak anonymous memory | `memory.peak` | Arena nodes | Arena args | Steps of the set's modules, elaboration and kernel | Whole command | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|
| one | 1 | 867 | 0.440 | 0.5 s | 130 MiB | 174 MiB | 398,960 | 54,404 | 3,531 and 6,979 | 11 s | accepted |
| ten | 10 | 239,225 | 0.586 | 0.6 s | 130 MiB | 621 MiB | 633,814 | 515,722 | 896,257 and 2,270,289 | 8 s | accepted |
| hundred | 100 | 2,394,939 | 1.561 | 1.6 s | 1,287 MiB | 1,368 MiB | 2,748,096 | 4,665,296 | 8,966,489 and 21,993,974 | 8 s | accepted |
| all | 1,000 | 22,699,046 | 11.513 | 11.6 s | 2,513 MiB | 2,671 MiB | 22,662,160 | 43,710,674 | 84,982,614 and 206,020,675 | 19 s | accepted |
| big | 2, and 3 twins | 157,874 each | 0.846 | 0.9 s | 649 MiB | 689 MiB | 586,099 | 416,276 | bytes: 585,676 and 993,064; words: 90,198 and 1,469,805 | 7 s | rejected, by the two broken twins alone |

The container had 6 CPUs and 16 GiB, and AnTT checked with its default of 8 tasks at once. "Input bytes" counts the
keys, owners and data of every account of a vector, its program's address and its instruction data; the vectors'
1,000 files hold 29.2 MB in all. `measure` samples anonymous memory every 0.2 s, so a run this short is sampled a
few times only and misses its peak, as `toolchain/README.md` warns: for one and ten, read `memory.peak`. The whole
command adds `check-rattle`'s tree hash, about ten seconds by `toolchain/README.md`, and the container's start.

In the run of all 1,000, all 3,000 declarations were admitted and every case module was checked by the kernel in
that run (`kernel_checked`). The report's trust lists no assumed item and the one native extension `nat`, whose
operations answered the arithmetic. The largest single task, an elaboration in the largest case's module, took
585,588 steps of the 50,000,000 that each declaration may take.

## Extrapolated, then measured

From one and ten alone, each case added 16 ms, which gives 0.44 + 999 × 0.016 = 16.6 s for 1,000, and `memory.peak`
grew by 50 MiB a case, which gives about 49 GiB. The run of all 1,000 took 11.5 s and 2.6 GiB. Two costs, then:

- **Time grows with the bytes of input**: 11.1 s for 22.7 MB beyond the 0.44 s that the libraries take, 0.49 µs a
  byte on 6 CPUs.
- **Memory has a kept part and a working part.** The session keeps every case in its arena: about 0.98 nodes and 1.92
  args an input byte, 4.2% and 8.1% of the room of 2^29 that each table has. The rest grew far less than the cases:
  ten times the input from a hundred to a thousand took twice the memory. That it is the work of the tasks in flight,
  which `-j` bounds, is inferred from these runs, not measured apart.

So one session can hold about 280 MB of input before its args table fills, and one case about 13 MB before its
elaboration meets the step limit, if both grow as measured. Neither was tried.

Writing the data as 64-bit words cut the largest case's elaboration from 585,676 steps to 90,198, and raised its
kernel check from 993,064 to 1,469,805, to unpack them: about the same in all, for text of 351 KB instead of 591 KB.
Bytes stay: a reader can set them beside `protoc`'s output, and the writer needs no packing.

## The twins

Each is a copy of set one's module, with one edit, checked in set big:

| Twin | Edit | Result |
|---|---|---|
| `TwinHashOff` | The recorded hash, one more | `hashes` refused: "computed as far as they go, the two types are `Path ℕ 7783942593370280246 7783942593370280247` (expected) and `Path ℕ 7783942593370280246 7783942593370280246` (found)"; `allows` admitted |
| `TwinIndexOff` | The one instruction account names index 6 of six accounts; `hashes` left out | `allows` refused: "computed as far as they go, the two types are `Path Bool false true` (expected) and `Path Bool false false` (found)" |
| `TwinHarmless` | The first byte of the program's own code, in no instruction account, one less | Both claims admitted |

A refusal is the report of a nonconformance as it would arrive: the module names the vector, the declaration names
the claim, and AnTT prints both sides as computed, the model's own hash among them.

## What the toy shows, and what it does not

- The toy's `may_give` allows all 1,000 inputs, and its buffer has the recorded hash in all 1,000: duplicates (537
  vectors), the program passed writable (324) and account pointers (518) included. This is T1 for the toy alone. Its
  layout was written after reading `verify/vectors/src/rebuild.rs` beside Agave's source, so it is not independent of
  that reader.
- The model will cost more than the toy. Its statics are Rattle `Static`s, a constant for each byte. It imports
  Rattle's logic, which a run without a cache checks again each time; the toy imports only `std` and `native`, whose
  check is the 0.44 s above. That fixed cost is not measured here.
- The claims compare a hash: two buffers that differ pass only if their XXH64 values collide. The regions and the
  fields' addresses, which the vectors also record, were not compared by the toy.
- Nothing in the toy compares account data. With account data mapped directly, as in all 1,000, the hashed buffer
  holds none of it, and `may_give` reads only each byte's bound: a writer that added 1 to every data byte and kept
  the lengths would have passed every claim, as a check of this record showed. The design below adds a claim for it.

## The design in full

The toy above was measured; nothing below was built. Every cost in this section is an estimate (T0).

### Where each part lives

| Part | Where | Kept | Why there |
|---|---|---|---|
| The case writer: `write-cases FIXTURES FOLDER`, text only, the cases and their twins | `verify/vectors`, beside `read-vectors` | Yes | It reads each vector with the reader that `docs/vectors.md` describes, with its refusals and counts, and imports nothing of ours (ADR-0003). The twins come from the judge's side, so a comparator beside the model cannot choose what it is tested on |
| The case format: the AnTT names and shapes that the writer prints | `docs/seams/cases.md`, a seventh seam | Yes | The only link between the writer and the harness, as the trace format is between a run and the simulator. It changes the six seams that the standard and `docs/ARCHITECTURE.md` list |
| The harness: the case records, `input_of`, the comparators and XXH64 | `theory/conformance/`, an AnTT project that mounts `spec/solana/` | Yes | AnTT that imports `spec/` lives in `theory/` |
| Hand-written cases and the kept negative examples | `theory/conformance/tests/` | Yes | Our own data, with `Verifies` lines that `check-trace` reads |
| The known refusals: one (vector, claim) pair a line, with its nonconformance and the SHA-256 of AnTT's message | `verify/vectors/known-refusals`, recorded data | Yes | The judge's side keeps what it expects to be refused. A vector's name and a digest hold none of its data |
| The generated cases and their cache | New folders outside every repository, made by each run | No | They copy the vectors' data, which `docs/vectors.md` says we never commit or publish |
| The command | `toolchain/check-vectors` | Yes | Beside `run-antt`, which runs every check of AnTT |

`toolchain/run-antt` mounts one folder, as `/work`, and the pinned Rattle checkout, as `/rattle`. The generated
project needs the harness too, so `run-antt` gains an option, which `check-vectors` alone passes, that also mounts
this repository, read only, at `/repo`; the generated `antt-project.json` names `/repo/theory/conformance`. That
mount is the working tree. Nothing checks it as `check-rattle` checks `/rattle`, so `check-vectors` refuses to run
while `git status --porcelain -- theory spec` prints anything, and prints the commit it checked. A tracked project
file still may not name `/repo`: `check-layers` refuses any absolute path but Rattle's (RQ-VER-044).

### A case module

The writer prints, for one vector, a module like the measured one: `case`, a value of the harness's `Case` that
restates the vector's input and its expected result, then the validator's claims, each `= refl`. Each account's data
is written once, as a definition of its own, and named on both sides: in the input, and as what its region must hold.

| Claim | It states | It covers | It does not cover |
|---|---|---|---|
| `allowed` | `may_give (input_of case) ≡ true`, or `≡ false` where the vector expects serialization to fail | The loader admits what the validator serialized (RQ-PLAT-005) | That the loader refuses anything: the twins and the kept negatives do that |
| `hashed` | The XXH64 of the buffer that the model's statics give equals the recorded hash | Every byte of the buffer: counts, markers, flags, keys, owners, balances, lengths, padding, rent epochs, instruction data, program address, account pointers (RQ-PLAT-023, RQ-PLAT-018) | Two buffers whose hashes collide; account data, which the buffer does not hold |
| `regions` | The model's regions equal the recorded ones: address, size, writable | Where each region lies, how long it is, and whether the program may write it | |
| `addresses` | For each instruction account, the addresses of its key, owner, balance and data, and its original length, equal the recorded ones | Where the program finds each field | |
| `holds_data` | Each account's data region, as the model's statics give it, holds exactly that account's bytes from the vector's input | That the model maps each account's own bytes, none shifted, changed or missing, from another account or the buffer | That a validator maps them so: no vector records data bytes after serialization. This rests on Agave's source, which maps the account's data as a region of its own (`docs/vectors.md`, `write_account`, lines 146 to 208) |

No claim covers what the vectors do not record: the registers at entry (`docs/vectors.md`: "Registers are not
recorded") and compute units. A vector that the reader refuses gets no module; the writer prints why, and the command
prints the count.

### The twins

For each vector the writer also writes twins, each a record update of `case`, and claims that each is refused. A twin
claim states that its comparator returns `false` on the twin, so a comparator that accepts too much fails the run:

| Twin | Edit | Claim |
|---|---|---|
| A loader twin for each clause of `may_give` that the case format lists, such as an instruction account that names no account | The input | `allows twin ≡ false` (RQ-PLAT-025) |
| A hash twin | The recorded hash plus one, modulo 2^64 | `hashed twin ≡ false` |
| A region twin | The first region's size plus one | `regions twin ≡ false` |
| An address twin | The first instruction account's key address plus one | `addresses twin ≡ false` |
| A data twin | The first byte of the first account with data, on the expected side alone, plus one modulo 256 | `holds_data twin ≡ false` |

The measured twins were written by hand and checked once; these are written for every vector.

### The command

`toolchain/check-vectors`:

1. Refuses a vector folder that `verify/vectors/fetch` does not verify, and uncommitted changes under `theory/` and
   `spec/`.
2. Makes two new folders outside every repository, one for the cases and one for their cache, and runs `write-cases`
   into the first and `read-vectors` over the same fixtures.
3. Runs `toolchain/run-antt` with the repository mounted, `ANTT_CACHE_DIR` set to the empty cache, and
   `antt report src`, under a deadline of 600 s. An empty cache folder of its own is a verdict of record, as AnTT's
   `docs/overview.md` says, and keeps the checked items for the next step.
4. Rechecks that cache with the slow kernel: `antt-core --kernel proved --allow-native-ext nat` (RQ-VER-017).
5. Fails unless the report's own modules are one for each vector the reader read and the root, each case module
   admits the declarations the case format fixes for it, and no file is no module: so a writer that drops a case, a
   claim or a `pub mod` line fails the run.
6. Fails unless the refused (vector, claim) pairs, with the SHA-256 of AnTT's message for each, equal the lines of
   `verify/vectors/known-refusals`: a refusal not listed fails, a listed pair that passes fails, and a listed pair
   refused for another reason, which changes the message, fails.
7. Prints the commit, the counts, and each refused pair with both sides as AnTT computed them; removes both folders.

A set whose input would pass about 280 MB is split by the writer into projects that run one after another, each its
own check and recheck. A case past about 13 MB needs its claims split into parts, each within a declaration's steps.

### What the additions cost

Estimated from the measurement, not run (T0):

- `holds_data` walks every byte of account data, as `allowed` already does, and the data twin walks the first
  account's once more: about one more pass over the input.
- The other twins share `case` and differ in one value; each claim re-evaluates the model on its twin, so a case's
  kernel work grows with the number of claims, about ten instead of two. A run of all 1,000 in the toy's terms would
  then take several times the 11.5 s measured, well under 600 s.
- The slow kernel's recheck: `antt-core` rechecked AnTT's `std`, 6,343 items, in 0.1 s (`toolchain/README.md`,
  Verdicts and checks). How long it takes over a cache that holds 22.7 MB of case data has not been measured.
- The model's own imports, Rattle's logic among them, are checked in every run, since the cache starts empty. Not
  measured.

### A vector that the model refuses

It is a fault of the model until shown otherwise, since a model loses to reality. It becomes a row of
`docs/assurance/NONCONFORMANCES.md` (fault: which claim of which vector; cause: from the two sides AnTT printed; should
have been caught by; guard added), and its pair goes in `verify/vectors/known-refusals` with that row's ID. The
writer still writes the validator's claim, so its other claims are checked as before. The fix removes the line and
adds a hand-written case to `theory/conformance/tests/` that fails without it. Where a vector lies outside what the
model claims to cover, such as features we do not model, the reader refuses it with that reason, and the requirement
says so; it is never left out in silence.

### A model too loose

The vectors show what validators did, so on their own they only catch a model that is too strict. A model that
allows too much is caught three ways:

- vectors whose expected result is a failure, whose claims are `≡ false` (none of the 1,000 serialization vectors at
  the pin fails; the syscall and instruction vectors record an error in their expected result, `docs/vectors.md`);
- the loader twins of every vector (RQ-PLAT-025);
- the kept negative examples of `theory/conformance/tests/`, our own inputs that no validator gives, one for each
  clause the loader has to refuse (RQ-PLAT-024), and the replies that each row exists to refuse (RQ-PLAT-016).

The comparator twins guard the comparators, which sit beside the model in `theory/`.

### The call rows, and the larger harnesses

The rows' `allows` takes the trace so far and one exchange (Rattle's
`rattle/logic/semantics/denotation/src/Platform.antt`, lines 55 to 69), so a syscall vector becomes a case the same
way, with sizes of another order:

| Harness | Vectors | Bytes in all | Largest |
|---|---|---|---|
| `syscall` | 7,576 | 642.9 MB | 9,551,556 |
| `syscall/fixtures/cpi` | 1,073 | 490.8 MB | |
| `syscall/fixtures/log` | 41 | 1.0 MB | |
| `instr` | 47,073 | 786.6 MB | 4,807,298 |
| `instr/fixtures/vm-programs` | 3,401 | 132.4 MB | |

```sh
cd "$RATTLE_SVM_VECTORS/test-vectors/stable"
for h in syscall instr; do
  find $h -name '*.fix' -print0 | xargs -0 stat -f '%z' | awk -v h=$h '{ s += $1; n++; if ($1 > m) m = $1 }
    END { printf "%s %d files %.1f MB largest %d\n", h, n, s / 1e6, m }'
done
```

(`stat -f '%z'` is BSD's; GNU's is `stat -c '%s'`.) These are file sizes, which hold the expected result too. As
whole memories the syscall vectors would fill the args tables of more than two sessions, and the largest would pass
the 13 MB that one case may take. So a case of a call holds its footprint: what the request sends and what the reply
fills, not the VM's whole memory. A syscall vector records the memory after the call only as hashes of the heap, the
stack and the input; to write the reply's bytes, the writer must run the call with Solana's own code in `verify/` and
check the result against those hashes first, as `read-vectors` checks its layout against the recorded hash.

## The toy, as checked

The project file of `toy/`:

```json
{"name": "toy", "mounts": {"std": "/rattle/antt/lib", "native": "/rattle/antt/lib/native"}, "native-extensions": ["nat"]}
```

`src/Lib.antt`:

```antt
pub mod Toy
pub mod Layout
pub mod Hash
pub mod HashFacts
```

`src/Toy.antt`, the input and the six checks:

```antt
-- A toy loader's input and its first checks, to measure what judging a model against vectors costs.

from Prim.Native.Nat use suc, zero, ℕ, ◌%◌, ◌/◌
from native.Bool use eqb, leb, ltb
from native.List use length, take
from std.Bool use Bool, false, true, ◌&&◌, ◌||◌
from std.List use List, [], map, ◌++◌, ◌∷◌

pub record Account : Type 0 where
  pub address : List ℕ
  pub lamports : ℕ
  pub executable : Bool
  pub owner : List ℕ
  pub contents : List ℕ

pub record InstructionAccount : Type 0 where
  pub index : ℕ
  pub is_signer : Bool
  pub is_writable : Bool

pub record Input : Type 0 where
  pub program_id : List ℕ
  pub accounts : List Account
  pub instruction_accounts : List InstructionAccount
  pub instruction_data : List ℕ
  pub has_account_pointers : Bool

pub record Case : Type 0 where
  pub input : Input
  pub buffer_xxh64 : ℕ

abbrev pub le_bytes : ℕ → ℕ → List ℕ
le_bytes zero v = []
le_bytes (suc k) v = (v % 256) ∷ le_bytes k (v / 256)

abbrev pub flatten : List (List ℕ) → List ℕ
flatten [] = []
flatten (part ∷ rest) = part ++ flatten rest

-- The first `count` bytes of 64-bit words, each little-endian.
abbrev pub unpack : ℕ → List ℕ → List ℕ
unpack count words = take count (flatten (map (le_bytes 8) words))

abbrev pub same_bytes : List ℕ → List ℕ → Bool
same_bytes [] [] = true
same_bytes [] (y ∷ ys) = false
same_bytes (x ∷ xs) [] = false
same_bytes (x ∷ xs) (y ∷ ys) = eqb x y && same_bytes xs ys

abbrev pub are_bytes : List ℕ → Bool
are_bytes [] = true
are_bytes (b ∷ rest) = ltb b 256 && are_bytes rest

abbrev pub is_key : List ℕ → Bool
is_key key = eqb (length key) 32 && are_bytes key

abbrev pub most_data_bytes : ℕ
most_data_bytes = 10485760

abbrev pub is_account : Account → Bool
is_account account =
    is_key account.address
    && is_key account.owner
    && ltb account.lamports 18446744073709551616
    && leb (length account.contents) most_data_bytes
    && are_bytes account.contents

abbrev pub all_accounts : List Account → Bool
all_accounts [] = true
all_accounts (account ∷ rest) = is_account account && all_accounts rest

abbrev pub name_accounts : ℕ → List InstructionAccount → Bool
name_accounts count [] = true
name_accounts count (entry ∷ rest) = ltb entry.index count && name_accounts count rest

abbrev pub has_account : List ℕ → List Account → Bool
has_account key [] = false
has_account key (account ∷ rest) = same_bytes account.address key || has_account key rest

-- The toy's loader allows an input whose keys, balances and lengths fit and whose accounts exist.
abbrev pub may_give : Input → Bool
may_give input =
    is_key input.program_id
    && all_accounts input.accounts
    && leb (length input.instruction_accounts) 255
    && name_accounts (length input.accounts) input.instruction_accounts
    && are_bytes input.instruction_data
    && has_account input.program_id input.accounts
```

`src/Layout.antt`, the buffer:

```antt
-- The bytes of a toy loader's input buffer, after Agave v4.5.0's `program-runtime/src/serialization.rs` with
-- account data in regions of its own: the buffer whose hash a serialization vector records.

from Prim.Native.Nat use suc, zero, ℕ, ◌%◌, ◌+◌, ◌-◌
from native.Bool use eqb
from native.List use get_or, length
from std.Bool use Bool, cond, false, not, true, ◌&&◌, ◌||◌
from std.List use List, [], map, ◌++◌, ◌∷◌
from toy.Toy use Account, Input, InstructionAccount, flatten, le_bytes, same_bytes

-- BPFLoader1111111111111111111111111111111111: the programs it owns get the old layout.
abbrev pub deprecated_loader : List ℕ
deprecated_loader = [ 2, 168, 246, 145, 78, 136, 161, 107, 189, 35, 149, 133, 95, 100, 4, 217,
    180, 244, 86, 183, 130, 27, 176, 20, 87, 73, 66, 140, 0, 0, 0, 0 ]

-- BPFLoaderUpgradeab1e11111111111111111111111
abbrev pub upgradeable_loader : List ℕ
upgradeable_loader = [ 2, 168, 246, 145, 78, 136, 161, 176, 226, 16, 21, 62, 247, 99, 174, 43,
    0, 194, 185, 61, 22, 193, 36, 210, 192, 83, 122, 16, 4, 128, 0, 0 ]

-- MM_INPUT_START of solana-sbpf 0.27.0.
abbrev pub input_start : ℕ
input_start = 17179869184

abbrev pub rent_epoch : ℕ
rent_epoch = 18446744073709551615

abbrev pub le8 : ℕ → List ℕ
le8 v = le_bytes 8 v

abbrev pub zeros : ℕ → List ℕ
zeros zero = []
zeros (suc k) = 0 ∷ zeros k

abbrev pub padding : ℕ → ℕ
padding n = (8 - n % 8) % 8

abbrev pub byte_of : Bool → ℕ
byte_of true = 1
byte_of false = 0

abbrev pub no_account : Account
no_account = record { address = []; lamports = 0; executable = false; owner = []; contents = [] }

abbrev pub account_of : Input → InstructionAccount → Account
account_of input entry = get_or input.accounts entry.index no_account

abbrev pub find_account : List ℕ → List Account → Account
find_account key [] = no_account
find_account key (account ∷ rest) = cond (same_bytes account.address key) account (find_account key rest)

-- A repeated account takes the OR of its occurrences' flags.
abbrev pub signs : List InstructionAccount → ℕ → Bool
signs [] index = false
signs (entry ∷ rest) index = (eqb entry.index index && entry.is_signer) || signs rest index

abbrev pub writes : List InstructionAccount → ℕ → Bool
writes [] index = false
writes (entry ∷ rest) index = (eqb entry.index index && entry.is_writable) || writes rest index

abbrev pub names_loader : Input → List InstructionAccount → Bool
names_loader input [] = false
names_loader input (entry ∷ rest) =
    same_bytes (account_of input entry).address upgradeable_loader || names_loader input rest

-- The program's own account is read-only unless the upgradeable loader is present.
abbrev pub is_writable : Input → InstructionAccount → Bool
is_writable input entry =
    writes input.instruction_accounts entry.index
    && (not (same_bytes (account_of input entry).address input.program_id)
      || same_bytes input.program_id upgradeable_loader
      || names_loader input input.instruction_accounts)

abbrev pub is_signer : Input → InstructionAccount → Bool
is_signer input entry = signs input.instruction_accounts entry.index

abbrev pub first_position : ℕ → List InstructionAccount → ℕ
first_position index [] = 0
first_position index (entry ∷ rest) = cond (eqb entry.index index) zero (suc (first_position index rest))

abbrev pub is_aligned : Input → Bool
is_aligned input = not (same_bytes (find_account input.program_id input.accounts).owner deprecated_loader)

abbrev pub aligned_flags : Input → InstructionAccount → List ℕ
aligned_flags input entry =
    255 ∷ byte_of (is_signer input entry) ∷ byte_of (is_writable input entry)
      ∷ byte_of (account_of input entry).executable ∷ zeros 4

abbrev pub old_flags : Input → InstructionAccount → List ℕ
old_flags input entry = 255 ∷ byte_of (is_signer input entry) ∷ byte_of (is_writable input entry) ∷ []

abbrev pub aligned_entry : Input → InstructionAccount → List ℕ
aligned_entry input entry =
    let account = account_of input entry in
    aligned_flags input entry
    ++ account.address
    ++ account.owner
    ++ le8 account.lamports
    ++ le8 (length account.contents)
    ++ zeros 8
    ++ le8 rent_epoch

abbrev pub old_entry : Input → InstructionAccount → List ℕ
old_entry input entry =
    let account = account_of input entry in
    old_flags input entry
    ++ account.address
    ++ le8 account.lamports
    ++ le8 (length account.contents)
    ++ account.owner
    ++ (byte_of account.executable ∷ le8 rent_epoch)

abbrev pub duplicate_entry : Bool → ℕ → List ℕ
duplicate_entry true first = first ∷ zeros 7
duplicate_entry false first = first ∷ []

abbrev pub entries : Input → Bool → ℕ → List InstructionAccount → List ℕ
entries input aligned position [] = []
entries input aligned position (entry ∷ rest) =
    cond (eqb (first_position entry.index input.instruction_accounts) position)
      (cond aligned (aligned_entry input entry) (old_entry input entry))
      (duplicate_entry aligned (first_position entry.index input.instruction_accounts))
    ++ entries input aligned (suc position) rest

-- The address space that one account takes in the aligned layout: its fields, its data, 10,240 bytes to grow
-- (MAX_PERMITTED_DATA_INCREASE) and padding to 8.
abbrev pub span : ℕ → ℕ
span data_bytes = 10336 + data_bytes + padding data_bytes

abbrev pub starts : Input → ℕ → ℕ → List ℕ → List InstructionAccount → List ℕ
starts input position address done [] = done
starts input position address done (entry ∷ rest) =
    cond (eqb (first_position entry.index input.instruction_accounts) position)
      (starts input (suc position) (address + span (length (account_of input entry).contents))
        (done ++ (address ∷ [])) rest)
      (starts input (suc position) (address + 8)
        (done ++ (get_or done (first_position entry.index input.instruction_accounts) 0 ∷ [])) rest)

abbrev pub body : Input → Bool → List ℕ
body input aligned =
    le8 (length input.instruction_accounts)
    ++ entries input aligned 0 input.instruction_accounts
    ++ le8 (length input.instruction_data)
    ++ input.instruction_data
    ++ input.program_id

-- With direct_account_pointers_in_program_input, the aligned layout ends with each account's address.
abbrev pub pointers : Input → List ℕ → List ℕ
pointers input so_far =
    cond input.has_account_pointers
      (zeros (padding (length so_far))
        ++ flatten (map le8 (starts input 0 (input_start + 8) [] input.instruction_accounts)))
      []

abbrev pub serialize : Input → List ℕ
serialize input =
    let aligned = is_aligned input in
    let so_far = body input aligned in
    so_far ++ cond aligned (pointers input so_far) []
```

`src/Hash.antt`, XXH64:

```antt
-- XXH64 with seed 0, the hash with which a serialization vector records the buffer (xxHash's published algorithm).

from Prim.Native.Nat use bit_xor, suc, zero, ℕ, ◌%◌, ◌*◌, ◌+◌, ◌-◌, ◌/◌, ◌^◌
from native.Bool use ltb
from native.List use drop, length, take
from std.Bool use cond
from std.List use List, [], ◌∷◌

abbrev pub word_room : ℕ
word_room = 18446744073709551616

abbrev pub wrap : ℕ → ℕ
wrap x = x % word_room

abbrev pub prime_1 : ℕ
prime_1 = 0x9e3779b185ebca87

abbrev pub prime_2 : ℕ
prime_2 = 0xc2b2ae3d27d4eb4f

abbrev pub prime_3 : ℕ
prime_3 = 0x165667b19e3779f9

abbrev pub prime_4 : ℕ
prime_4 = 0x85ebca77c2b2ae63

abbrev pub prime_5 : ℕ
prime_5 = 0x27d4eb2f165667c5

-- A 64-bit value rotated left by `r` bits, for `r` from 1 to 63.
abbrev pub rotl : ℕ → ℕ → ℕ
rotl x r = wrap (x * 2 ^ r) + x / 2 ^ (64 - r)

abbrev pub round : ℕ → ℕ → ℕ
round accumulator lane = wrap (rotl (wrap (accumulator + lane * prime_2)) 31 * prime_1)

abbrev pub le_value : List ℕ → ℕ
le_value [] = 0
le_value (b ∷ rest) = b + 256 * le_value rest

pub record Lanes : Type 0 where
  pub first : ℕ
  pub second : ℕ
  pub third : ℕ
  pub fourth : ℕ

abbrev pub stripe : Lanes → List ℕ → Lanes
stripe v s = record {
    first = round v.first (le_value (take 8 s));
    second = round v.second (le_value (take 8 (drop 8 s)));
    third = round v.third (le_value (take 8 (drop 16 s)));
    fourth = round v.fourth (le_value (take 8 (drop 24 s))) }

abbrev pub stripes : ℕ → List ℕ → Lanes → Lanes
stripes zero s v = v
stripes (suc k) s v = stripes k (drop 32 s) (stripe v (take 32 s))

abbrev pub initial_lanes : Lanes
initial_lanes = record {
    first = wrap (prime_1 + prime_2);
    second = prime_2;
    third = 0;
    fourth = word_room - prime_1 }

abbrev pub merge : ℕ → ℕ → ℕ
merge h lane = wrap (bit_xor h (round 0 lane) * prime_1 + prime_4)

abbrev pub merged : Lanes → ℕ
merged v =
    let h = wrap (rotl v.first 1 + rotl v.second 7 + rotl v.third 12 + rotl v.fourth 18) in
    merge (merge (merge (merge h v.first) v.second) v.third) v.fourth

abbrev pub words : ℕ → ℕ → List ℕ → ℕ
words zero h r = h
words (suc k) h r =
    words k (wrap (rotl (bit_xor h (round 0 (le_value (take 8 r)))) 27 * prime_1 + prime_4)) (drop 8 r)

abbrev pub halves : ℕ → ℕ → List ℕ → ℕ
halves zero h r = h
halves (suc k) h r =
    halves k (wrap (rotl (bit_xor h (wrap (le_value (take 4 r) * prime_1))) 23 * prime_2 + prime_3)) (drop 4 r)

abbrev pub singles : ℕ → List ℕ → ℕ
singles h [] = h
singles h (b ∷ rest) = singles (wrap (rotl (bit_xor h (wrap (b * prime_5))) 11 * prime_1)) rest

abbrev pub avalanche : ℕ → ℕ
avalanche h =
    let a = wrap (bit_xor h (h / 2 ^ 33) * prime_2) in
    let b = wrap (bit_xor a (a / 2 ^ 29) * prime_3) in
    bit_xor b (b / 2 ^ 32)

abbrev pub xxh64 : List ℕ → ℕ
xxh64 bytes =
    let n = length bytes in
    let start = cond (ltb n 32) prime_5 (merged (stripes (n / 32) bytes initial_lanes)) in
    let tail = drop (32 * (n / 32)) bytes in
    let after_words = words (length tail / 8) (wrap (start + n)) tail in
    let rest = drop (8 * (length tail / 8)) tail in
    let after_halves = halves (length rest / 4) after_words rest in
    avalanche (singles after_halves (drop (4 * (length rest / 4)) rest))
```

`src/HashFacts.antt`, five published hashes, checked in set one:

```antt
-- XXH64 against published values, the ones that verify/vectors/src/xxh64.rs tests.

from std.List use [], ◌∷◌
from std.Path use refl, ◌≡◌
from toy.Hash use xxh64

-- The hash of no bytes.
pub hashes_no_bytes : xxh64 [] ≡ 0xef46db3751d8e999
hashes_no_bytes = refl

-- The hash of three bytes, in singles.
pub hashes_three_bytes : xxh64 [ 97, 98, 99 ] ≡ 0x44bc2cf5ad770999
hashes_three_bytes = refl

-- The hash of exactly one stripe of 32 bytes.
pub hashes_one_stripe : xxh64 [ 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 97, 98, 99, 100, 101, 102, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 97, 98, 99, 100, 101, 102 ] ≡ 0x642a94958e71e6c5
hashes_one_stripe = refl

-- The hash of a stripe, a word, a half and a byte.
pub hashes_a_stripe_and_every_tail : xxh64 [ 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44 ] ≡ 0x10fdd84d6409abdf
hashes_a_stripe_and_every_tail = refl

-- The hash of three stripes and a half.
pub hashes_three_stripes : xxh64 [ 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99 ] ≡ 0x6ac1e58032166597
hashes_three_stripes = refl
```

## The script

`cases.py`, run with Python 3 in isolated mode (`-I`), from a folder of its own:

```python
"""Reads serialization vectors through protoc and writes AnTT case modules, or sizes.

Usage:
  python3 -I cases.py sizes FIXTURES PROTOSOL
  python3 -I cases.py module FIXTURES PROTOSOL VECTOR MODULE [words]
"""

import codecs
import os
import re
import subprocess
import sys

VASA = 14857268639314979073
DIRECT_MAPPING = 3847089712262519209
POINTERS = 4838591498929587212


def decode(path, protosol):
    proto = os.path.join(protosol, "proto")
    with open(path, "rb") as handle:
        out = subprocess.run(
            ["protoc", "--decode=org.solana.sealevel.v1.VMSerializationFixture", "-I", proto,
             os.path.join(proto, "vm_serialization.proto")],
            stdin=handle, capture_output=True, check=True)
    return parse(out.stdout.decode("ascii"))


FIELD = re.compile(r'^\s*([a-z_]+): (.*)$')
OPEN = re.compile(r'^\s*([a-z_]+) \{$')


def parse(text):
    root = {}
    stack = [root]
    for line in text.splitlines():
        field = FIELD.match(line)
        if field:
            stack[-1].setdefault(field.group(1), []).append(value(field.group(2)))
            continue
        block = OPEN.match(line)
        if block:
            child = {}
            stack[-1].setdefault(block.group(1), []).append(child)
            stack.append(child)
            continue
        if line.strip() == "}":
            stack.pop()
            continue
        raise ValueError("unread line: " + line[:80])
    return root


def value(text):
    if text.startswith('"'):
        return codecs.escape_decode(text[1:-1].encode("latin-1"))[0]
    if text in ("true", "false"):
        return text == "true"
    return int(text)


def one(block, key, default):
    return block.get(key, [default])[0]


def case_of(tree):
    given = tree["input"][0]
    features = given.get("features", [{}])[0].get("features", [])
    if VASA not in features or DIRECT_MAPPING not in features:
        raise ValueError("an address space other than the one every vector at the pin has")
    output = tree["output"][0]
    if one(output, "has_error", False):
        raise ValueError("serialization fails")
    accounts = [{
        "address": one(a, "address", b""),
        "lamports": one(a, "lamports", 0),
        "executable": one(a, "executable", False),
        "owner": one(a, "owner", b""),
        "data": one(a, "data", b""),
    } for a in given.get("accounts", [])]
    entries = [{
        "index": one(e, "index", 0),
        "is_signer": one(e, "is_signer", False),
        "is_writable": one(e, "is_writable", False),
    } for e in given.get("instr_accounts", [])]
    return {
        "program_id": one(given, "program_id", b""),
        "accounts": accounts,
        "entries": entries,
        "data": one(given, "data", b""),
        "pointers": POINTERS in features,
        "hash": one(output, "serialized_memory_hash", 0),
    }


def byte_list(data):
    if not data:
        return "[]"
    rows = [", ".join(str(b) for b in data[i:i + 40]) for i in range(0, len(data), 40)]
    return "[ " + ",\n        ".join(rows) + " ]"


def word_list(data):
    words = [int.from_bytes(data[i:i + 8], "little") for i in range(0, len(data), 8)]
    if not words:
        return "unpack 0 []"
    rows = [", ".join(str(w) for w in words[i:i + 8]) for i in range(0, len(words), 8)]
    return "unpack " + str(len(data)) + " [ " + ",\n        ".join(rows) + " ]"


def boolean(flag):
    return "true" if flag else "false"


def module_text(case, source, words):
    bytes_of = word_list if words else byte_list
    accounts = ",\n      ".join(
        "record {\n        address = " + byte_list(a["address"])
        + ";\n        lamports = " + str(a["lamports"])
        + ";\n        executable = " + boolean(a["executable"])
        + ";\n        owner = " + byte_list(a["owner"])
        + ";\n        contents = " + bytes_of(a["data"]) + " }"
        for a in case["accounts"])
    entries = ",\n      ".join(
        "record { index = " + str(e["index"]) + "; is_signer = " + boolean(e["is_signer"])
        + "; is_writable = " + boolean(e["is_writable"]) + " }"
        for e in case["entries"])
    uses = "from toy.Toy use Case, may_give, unpack\n" if words else "from toy.Toy use Case, may_give\n"
    return (
        "-- The case of one serialization vector, " + source + ".\n"
        "-- It holds the vector's data, so it is never kept in a repository.\n"
        "from Prim.Native.Nat use ℕ\n"
        "from std.Bool use false, true\n"
        "from std.List use [], ◌∷◌\n"
        "from std.Path use refl, ◌≡◌\n"
        + uses +
        "from toy.Layout use serialize\n"
        "from toy.Hash use xxh64\n"
        "\n"
        "abbrev pub case : Case\n"
        "case = record {\n"
        "    input = record {\n"
        "      program_id = " + byte_list(case["program_id"]) + ";\n"
        "      accounts = [ " + accounts + " ];\n"
        "      instruction_accounts = " + ("[ " + entries + " ]" if entries else "[]") + ";\n"
        "      instruction_data = " + bytes_of(case["data"]) + ";\n"
        "      has_account_pointers = " + boolean(case["pointers"]) + " };\n"
        "    buffer_xxh64 = " + str(case["hash"]) + " }\n"
        "\n"
        "-- The toy loader allows the input that a validator serialized.\n"
        "pub allows : may_give case.input ≡ true\n"
        "allows = refl\n"
        "\n"
        "-- The toy layout's bytes have the hash that the validator's had.\n"
        "pub hashes : xxh64 (serialize case.input) ≡ case.buffer_xxh64\n"
        "hashes = refl\n")


def sizes(fixtures, protosol):
    names = sorted(n for n in os.listdir(fixtures) if n.endswith(".fix"))
    whole = named = most = 0
    largest = ""
    for name in names:
        case = case_of(decode(os.path.join(fixtures, name), protosol))
        total = len(case["program_id"]) + len(case["data"]) + sum(
            len(a["address"]) + len(a["owner"]) + len(a["data"]) for a in case["accounts"])
        indexes = {e["index"] for e in case["entries"]}
        used = len(case["program_id"]) + len(case["data"]) + sum(
            len(a["address"]) + len(a["owner"]) + len(a["data"])
            for i, a in enumerate(case["accounts"]) if i in indexes)
        whole += total
        named += used
        if total > most:
            most, largest = total, name
        print(name, total, used, len(case["accounts"]), len(case["entries"]),
              boolean(case["pointers"]))
    print("vectors", len(names), "input bytes", whole, "bytes of named accounts", named,
          "largest", largest, most)


def main(arguments):
    if arguments[0] == "sizes":
        sizes(arguments[1], arguments[2])
        return
    fixtures, protosol, vector, module = arguments[1:5]
    words = arguments[5:] == ["words"]
    case = case_of(decode(os.path.join(fixtures, vector), protosol))
    sys.stdout.write(module_text(case, "test-vectors stable/vm_serialization " + vector[:12], words))


if __name__ == "__main__":
    main(sys.argv[1:])
```
