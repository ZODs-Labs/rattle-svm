# Case format

Status: Frozen. This document is seam S7, and changes only by an ADR.

A case is one conformance vector written as AnTT data, with claims about our model on it, each decided by evaluation
(ADR-0010). `write-cases`, in `verify/vectors`, writes one for each serialization vector that the vector reader reads.
The conformance harness, `theory/conformance`, defines the types that a case is written in and the comparators that
decide its claims. `toolchain/check-vectors` checks the cases with AnTT and then removes them. This document fixes the
text that the writer prints and the names that the harness gives it. It says nothing about the model: how the harness
makes the model's input from a case, and how the model lays that input out, are theirs.

Two words are used as ADR-0010 uses them. A **comparator** is a function `Case → Bool` of the harness that compares
what the model gives for a case with what the case records. A **twin** is a copy of a case with one edit, written
beside it, that a comparator must refuse: a **loader twin** edits the input into one that no validator gives, and a
**comparator twin** puts one recorded value off by one.

## What a run writes

`write-cases FIXTURES FOLDER` makes `FOLDER`, which must not exist yet, and writes one AnTT project into it:

| File | Holds |
|---|---|
| `antt-project.json` | The project file below |
| `src/Lib.antt` | The root module: one `pub mod` line for each case module |
| `src/<module>.antt` | One case module for each vector that the reader reads |

It writes nothing else, since `check-vectors` fails a run in which a file is no module (ADR-0010's details, The
command, step 5). The project file is this text, with a line feed at its end:

```json
{
  "name": "Cases",
  "mounts": {
    "Conformance": "/repo/theory/conformance",
    "native": "/rattle/antt/lib/native",
    "std": "/rattle/antt/lib"
  },
  "native-extensions": ["nat", "char", "string"]
}
```

- `/repo` is this repository, which `toolchain/run-antt` mounts, read only, for `check-vectors` alone (ADR-0010);
  `/rattle` is the pinned Rattle checkout. No tracked project file may name `/repo` (RQ-VER-044).
- A module may import only from its own library and the libraries that its project file mounts, nothing reached
  through them (Rattle's `antt/docs/packaging.md`, line 338). So the project mounts every library that a case module
  imports from: the harness, and AnTT's `std` and `native`.
- A check enables the native extensions that the project file it starts from names, and asks no mounted library's
  file for them (`packaging.md`, line 347), so the harness, the model and Rattle's logic are checked with this list.
  It is the one that `spec/solana/antt-project.json` names, and a model that needs another changes this document. No
  axiom is listed.

`src/Lib.antt` is one comment line, then a line `pub mod <module>` for each case module, in the byte order of the
vectors' file names, which is the order in which the reader reads them.

## Which vectors get a case

Every vector that the reader reads gets one case module, and no other vector gets one. For each vector that the
reader refuses, the writer prints its file name and the reader's reason. The case format states only an input with
both `virtual_address_space_adjustments` and `account_data_direct_mapping` on, as all 1,000 vectors at the pin have
(`docs/vectors.md`, Counts), and only a vector whose file name, less `.fix`, holds nothing but ASCII letters, digits
and `_`, as all 1,000 do. The reader refuses any other vector with that reason, so the case modules are exactly as
many as the vectors that the reader reads.

A case module's name is `Case_` followed by the vector's file name less `.fix`. So
`0123456789abcdef0123456789abcdef01234567_7.fix` gives `Case_0123456789abcdef0123456789abcdef01234567_7`, and the file
name is the module's name less `Case_`, with `.fix` after it.

## The harness's types

`theory/conformance` is an AnTT project named `Conformance`, whose root declares `pub mod Case` and
`pub mod Comparators`. Its module `Conformance.Case` declares these types, with these fields in this order, all `pub`;
their doc lines are the harness's to write:

```antt
from Prim.Native.Nat use ℕ
from std.Bool use Bool
from std.List use List

pub record Account : Type 0 where
  pub address : List ℕ
  pub lamports : ℕ
  pub is_executable : Bool
  pub owner : List ℕ
  pub data_bytes : List ℕ

pub record InstructionAccount : Type 0 where
  pub account_index : ℕ
  pub is_signer : Bool
  pub is_writable : Bool

pub record Region : Type 0 where
  pub vm_address : ℕ
  pub size_bytes : ℕ
  pub is_writable : Bool

pub record AccountAddresses : Type 0 where
  pub key_address : ℕ
  pub owner_address : ℕ
  pub lamports_address : ℕ
  pub data_address : ℕ
  pub original_data_bytes : ℕ

pub record Layout : Type 0 where
  pub buffer_xxh64 : ℕ
  pub regions : List Region
  pub account_addresses : List AccountAddresses
  pub data_region_bytes : List (List ℕ)

pub data Expected : Type 0 where
  fails : Expected
  serialized : Layout → Expected

pub record Case : Type 0 where
  pub program_id : List ℕ
  pub accounts : List Account
  pub instruction_accounts : List InstructionAccount
  pub instruction_data : List ℕ
  pub has_account_pointers : Bool
  pub expected : Expected
```

Each field but one restates a field of the vector, named here as protosol's `vm_serialization.proto`, `instr.proto`
and `context.proto` name it, and as the reader reads it (`verify/vectors/src/case.rs`):

| Field | Holds | The vector's field |
|---|---|---|
| `Case.program_id` | The key of the program that the instruction calls | `InstrContext.program_id` |
| `Case.accounts` | Every account of the input, in the vector's order, also those that no instruction account names, such as the program's own | `InstrContext.accounts` |
| `Account.address`, `Account.owner` | Keys, 32 numbers each | `AcctState.address`, `AcctState.owner` |
| `Account.lamports` | The balance | `AcctState.lamports` |
| `Account.is_executable` | Whether the account holds a program | `AcctState.executable` |
| `Account.data_bytes` | The account's data | `AcctState.data` |
| `Case.instruction_accounts` | The instruction's accounts in order, repeats included, each with the flags that the instruction gives that place. Merging a repeated account's flags and demoting the program's own account are the model's to do (RQ-PLAT-018) | `InstrContext.instr_accounts` |
| `InstructionAccount.account_index` | Which of `Case.accounts` it names, counted from 0 | `InstrAcct.index` |
| `Case.instruction_data` | The instruction data | `InstrContext.data` |
| `Case.has_account_pointers` | Whether `direct_account_pointers_in_program_input` is on, so that the input ends with each account's address | `InstrContext.features` |
| `Case.expected` | `fails` where the vector says that serialization fails, and `serialized` with the layout otherwise | `VMSerializationEffects.has_error` |
| `Layout.buffer_xxh64` | The XXH64, seed 0, of the serialized buffer, which holds no account data | `serialized_memory_hash` |
| `Layout.regions` | The input regions, in order | `vm_input_memory_regions` |
| `Region.vm_address`, `Region.size_bytes`, `Region.is_writable` | Where the region starts, its length, whether the program may write to it | `vm_address`, `region_size`, `is_writable` |
| `Layout.account_addresses` | For each instruction account, in order, repeats included, where its fields lie | `serialized_account_metadata` |
| `AccountAddresses` | The VM addresses of the key, owner, lamports and data, and the data length when serialized | `vm_key_addr`, `vm_owner_addr`, `vm_lamports_addr`, `vm_data_addr`, `original_data_len` |
| `Layout.data_region_bytes` | For each instruction account, in order, repeats included, the bytes that its data region must hold: the data of the account it names, from the input | None |

No vector records `data_region_bytes`: it rests on Agave's source, which maps each account's data as a region of its
own (`docs/vectors.md`, `write_account`). A case leaves out what the model does not read or the vector does not
record: the compute units (`InstrContext.cu_avail`), the features beyond the two that every case has on and the
one that `has_account_pointers` gives, and the registers. Nor does it hold the account's rent epoch: Agave v4.5.0
writes `u64::MAX` in its place for every account (`program-runtime/src/serialization.rs`, lines 423 and 583), and
the model writes the same.

## The comparators

The harness's module `Conformance.Comparators` declares five comparators, each `abbrev pub <name> : Case → Bool`:

| Comparator | True when | Claim |
|---|---|---|
| `may_give_input` | The model's loader may give the case's input, by its `may_give` (Rattle's `rattle/logic/guarantees/src/Verified.antt`, lines 25 to 28) | `allowed` |
| `gives_recorded_hash` | The case is `serialized`, and the XXH64, seed 0, of the buffer that the model's statics give, without account data, is `buffer_xxh64` | `hashed` |
| `gives_recorded_regions` | The case is `serialized`, and the input regions that the model gives are `regions`: in order, each with its address, size and whether the program may write to it | `regions` |
| `gives_recorded_addresses` | The case is `serialized`, and for each instruction account, in order, the model puts its key, owner, lamports and data at the addresses in `account_addresses`, and gives its original data length | `addresses` |
| `gives_data_region_bytes` | The case is `serialized`, and for each instruction account, in order, the data region that the model gives holds exactly the bytes in `data_region_bytes` | `holds_data` |

A definition is shut to its users unless it is `abbrev` or opened by an `unfolding` line (Rattle's
`skills/antt/SKILL.md`, Definitions are shut), and a case module has no such line. So each comparator, and everything
that it computes with, unfolds where a case uses it. Each claim is one declaration, so its evaluation must fit within
the 50,000,000 steps that AnTT gives a declaration (`SKILL.md`, At a limit).

## A case module

A case module holds, in this order:

1. One comment line, which names the vector and says that the module copies its data.
2. The imports below.
3. For each account of `Case.accounts`, counted `j` from 0: `account_data_<j>`, its data, and then `account_<j>`, the
   account, whose `data_bytes` is `account_data_<j>`.
4. For a serialized case, `layout`. Its `data_region_bytes` lists, for each instruction account, the
   `account_data_<j>` of the account that it names.
5. `case`, whose `accounts` lists each `account_<j>`, and whose `expected` is `serialized layout`, or `fails`.
6. The claims below.
7. For a serialized case, the twins below, in the order of their tables, each its value and then its claim.

So each account's data is written once and named on both sides: as the input, in `account_<j>`, and as what its data
region must hold, in `layout`. The claims are `pub`, as in the cases that ADR-0010's details measured, and the
values `abbrev pub`, so that they unfold where the claims compute and may stand in a `pub` claim's type.

Each `use` list names exactly the names that the module uses, in the order of the examples, since AnTT warns of a
name that is brought in and not used. A serialized case with every twin imports this:

```antt
from Conformance.Case use Account, Case, Layout, serialized
from Conformance.Comparators use
    gives_data_region_bytes, gives_recorded_addresses, gives_recorded_hash, gives_recorded_regions, may_give_input
from Prim.Native.Nat use ℕ
from native.List use drop
from std.Bool use false, true
from std.List use List, [], ◌∷◌
from std.Path use refl, ◌≡◌
```

A serialized case without the data twin has no `native.List` line. A case that fails imports `Account, Case, fails`
from `Conformance.Case` and `may_give_input` alone from `Conformance.Comparators`, has no `native.List` line, and
brings in `true` only if one of its flags is true. A case with no account names none of `Account`, `List` and `ℕ`.

Each claim is written `pub <claim> : <type>`, then `<claim> = refl`:

| Claim | Type | Requirement |
|---|---|---|
| `allowed` | `may_give_input case ≡ true`, or `may_give_input case ≡ false` for a case that fails | RQ-PLAT-005 |
| `hashed` | `gives_recorded_hash case ≡ true` | RQ-PLAT-023, RQ-PLAT-018 |
| `regions` | `gives_recorded_regions case ≡ true` | RQ-PLAT-023 |
| `addresses` | `gives_recorded_addresses case ≡ true` | RQ-PLAT-023 |
| `holds_data` | `gives_data_region_bytes case ≡ true` | RQ-PLAT-023 |

A case that fails has `allowed` alone, and no twins. A case module declares what this section and the next list, and
nothing else, so `check-vectors` can count each module's declarations from what the reader read, never from what the
writer wrote (RQ-VER-060).

## The twins

Each twin is `abbrev pub twin_<edit> : Case`, a record update of `case`, and its claim is
`pub twin_<edit>_refused : <comparator> twin_<edit> ≡ false`, then `twin_<edit>_refused = refl`. So a comparator that
accepts too much fails the run. The twins come from the writer, on the judge's side, so that a comparator beside the
model cannot choose what it is tested on (ADR-0010's details, Where each part lives).

A loader twin's input is one that no validator gives a program: Agave v4.5.0 either cannot hold it or fails to
serialize it. Its comparator is `may_give_input` (RQ-PLAT-025). The sources are files of Agave at that tag; `[S]` is
`program-runtime/src/serialization.rs`.

| Twin | Edit | Written when | Why no validator gives it |
|---|---|---|---|
| `twin_index_past_accounts` | `instruction_accounts` with one more first: `record { account_index = <n>; is_signer = false; is_writable = false }`, where `n` is the number of accounts | Always | `serialize_parameters` unwraps the lookup of each instruction account (`[S]`, lines 274 to 286), which finds nothing past the transaction's accounts (`transaction-context/src/instruction.rs`, lines 148 to 163). A top-level instruction's indexes are looked up by an `expect`, which panics past them (`program-runtime/src/invoke_context.rs`, line 569) |
| `twin_owner_of_31_bytes` | `accounts` with `account_0` replaced by `record account_0 { owner = <its first 31 bytes> }` | At least one account | Keys and owners are written as a `Pubkey` of 32 bytes (`[S]`, lines 416, 420, 578 and 579; `size_of::<Pubkey>()`, lines 380, 383, 531 and 532) |
| `twin_lamports_past_u64` | `accounts` with `account_0` replaced by `record account_0 { lamports = 18446744073709551616 }` | At least one account | Lamports are a `u64` (`[S]`, lines 417 and 580) |
| `twin_data_byte_past_255` | `accounts` with `account_0` replaced by `record account_0 { data_bytes = 256 ∷ account_data_0 }` | At least one account | An account's data is bytes, which `write_account` maps (`[S]`, lines 146 to 208) |
| `twin_instruction_byte_past_255` | `instruction_data = 256 ∷ case.instruction_data` | Always | The instruction data is `&[u8]` (`[S]`, lines 358 and 512, written at 436 and 437) |
| `twin_program_not_an_account` | `program_id` replaced by the least key, comparing bytes from the first, that is no account's address | Always | The program's key is that of an account of the transaction, or serialization fails with `MissingAccount` (`[S]`, line 270; `transaction-context/src/instruction.rs`, lines 186 to 192; `transaction-context/src/transaction.rs`, lines 264 to 271) |

Every account that an edit does not replace keeps its name in the rewritten list. The least key that no account has
is found among the first `n + 1` keys in that order: all zeros, then zeros and a last byte of 1, and so on.

Clauses whose twin would be large, such as more than 255 instruction accounts (`[S]`, lines 265 to 268), are left to
the kept negative examples in `theory/conformance/tests` (RQ-PLAT-024), never to a twin. If a validator does give an
input that a loader twin makes, the twin is wrong, not the model, and an ADR removes it.

A comparator twin keeps the input and changes one recorded value. Its comparator is the one that reads that value:

| Twin | Edit | Written when | Comparator |
|---|---|---|---|
| `twin_hash_off_by_one` | `buffer_xxh64` plus one, modulo 2^64 | Always | `gives_recorded_hash` |
| `twin_region_off_by_one` | The first region's `size_bytes` plus one | `regions` is not empty | `gives_recorded_regions` |
| `twin_address_off_by_one` | The first entry of `account_addresses`, its `key_address` plus one | `account_addresses` is not empty | `gives_recorded_addresses` |
| `twin_data_off_by_one` | The first entry of `data_region_bytes` that is not empty, `account_data_<j>` with first byte `b`, becomes `<b + 1 modulo 256> ∷ drop 1 account_data_<j>` | An entry is not empty | `gives_data_region_bytes` |

Each is written `record case { expected = serialized (record layout { <field> = <value> }) }`. The region and address
twins write their whole list again with the one value changed; the data twin writes its list of names again, with the
one entry changed.

## Names

AnTT's reserved words are never names, and `data` is one of them (`antt/docs/elaborator/s2-lexing-layout-mixfix.md`,
line 19). `V` is a name that every file has in scope from `Prim` (`antt/docs/surface-syntax.md`, line 469). So:

- No field or definition is called `data`: the account's is `data_bytes`, and the instruction's `instruction_data`. A
  `_` marks nothing in a name, so `data_bytes` is one name (`surface-syntax.md`, line 336).
- A module's name begins with `Case_`, so it is never `V` or a reserved word. A vector's file name alone could read
  as a number: AnTT takes a run of digits and `_` as a numeral, and a run that begins `0b` as a binary one
  (`s2-lexing-layout-mixfix.md`, line 16), and a file name of hexadecimal digits may begin `0b`.
- The names that a case module declares are those above. None is a reserved word, or a name of `Prim` that
  `surface-syntax.md`, line 469, lists.

## Text

- UTF-8, a line feed at the end of every line and the last, no carriage return, tab, byte-order mark or space at the
  end of a line.
- Every integer is written in full in decimal, with no sign, separator or leading zero, as a native `ℕ`: no value is
  wrapped or cut.
- A list is `[]`, or `[ a, b, c ]` with a space inside each bracket, since `[1` is a `Parse` error (`SKILL.md`,
  Habits to drop). A record literal, `record { … }`, gives every field in the order of its declaration; a record
  update, `record r { … }`, gives the fields that it changes.
- A line that continues a declaration is indented. Line breaks and indentation are the writer's, and its golden file
  fixes them; only AnTT reads them.
- The same vectors give the same bytes: nothing in a case comes from the time, a path or the machine.

## Examples

These show the shape of each file. Their keys, numbers and bytes are made up, and no validator gave them: the hash is
not this buffer's. The cases written for the pinned vectors are the evidence.

`src/Lib.antt`:

```antt
-- One case module for each serialization vector that the reader read, in the byte order of their file names.

pub mod Case_0123456789abcdef0123456789abcdef01234567_7
pub mod Case_fedcba9876543210fedcba9876543210fedcba98_8
```

`src/Case_0123456789abcdef0123456789abcdef01234567_7.antt`, a serialized case with two accounts, of which the
second is the program's own, and one instruction account:

```antt
-- The case of serialization vector 0123456789abcdef0123456789abcdef01234567_7.fix. It copies its data: never keep it.

from Conformance.Case use Account, Case, Layout, serialized
from Conformance.Comparators use
    gives_data_region_bytes, gives_recorded_addresses, gives_recorded_hash, gives_recorded_regions, may_give_input
from Prim.Native.Nat use ℕ
from native.List use drop
from std.Bool use false, true
from std.List use List, [], ◌∷◌
from std.Path use refl, ◌≡◌

abbrev pub account_data_0 : List ℕ
account_data_0 = [ 7, 0, 255 ]

abbrev pub account_0 : Account
account_0 = record {
    address = [ 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1 ];
    lamports = 1000000;
    is_executable = false;
    owner = [ 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2 ];
    data_bytes = account_data_0 }

abbrev pub account_data_1 : List ℕ
account_data_1 = [ 127, 69, 76, 70 ]

abbrev pub account_1 : Account
account_1 = record {
    address = [ 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2 ];
    lamports = 1;
    is_executable = true;
    owner = [ 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3 ];
    data_bytes = account_data_1 }

abbrev pub layout : Layout
layout = record {
    buffer_xxh64 = 1234567890123456789;
    regions = [
      record { vm_address = 17179869184; size_bytes = 96; is_writable = true },
      record { vm_address = 17179869280; size_bytes = 3; is_writable = true },
      record { vm_address = 17179879523; size_bytes = 55; is_writable = true } ];
    account_addresses = [
      record {
        key_address = 17179869200;
        owner_address = 17179869232;
        lamports_address = 17179869264;
        data_address = 17179869280;
        original_data_bytes = 3 } ];
    data_region_bytes = [ account_data_0 ] }

abbrev pub case : Case
case = record {
    program_id = [ 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2 ];
    accounts = [ account_0, account_1 ];
    instruction_accounts = [ record { account_index = 0; is_signer = true; is_writable = true } ];
    instruction_data = [ 1, 2 ];
    has_account_pointers = false;
    expected = serialized layout }

pub allowed : may_give_input case ≡ true
allowed = refl

pub hashed : gives_recorded_hash case ≡ true
hashed = refl

pub regions : gives_recorded_regions case ≡ true
regions = refl

pub addresses : gives_recorded_addresses case ≡ true
addresses = refl

pub holds_data : gives_data_region_bytes case ≡ true
holds_data = refl

abbrev pub twin_index_past_accounts : Case
twin_index_past_accounts = record case {
    instruction_accounts =
      record { account_index = 2; is_signer = false; is_writable = false } ∷ case.instruction_accounts }

pub twin_index_past_accounts_refused : may_give_input twin_index_past_accounts ≡ false
twin_index_past_accounts_refused = refl

abbrev pub twin_owner_of_31_bytes : Case
twin_owner_of_31_bytes = record case {
    accounts = [
      record account_0 {
        owner = [ 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2 ] },
      account_1 ] }

pub twin_owner_of_31_bytes_refused : may_give_input twin_owner_of_31_bytes ≡ false
twin_owner_of_31_bytes_refused = refl

abbrev pub twin_lamports_past_u64 : Case
twin_lamports_past_u64 = record case {
    accounts = [ record account_0 { lamports = 18446744073709551616 }, account_1 ] }

pub twin_lamports_past_u64_refused : may_give_input twin_lamports_past_u64 ≡ false
twin_lamports_past_u64_refused = refl

abbrev pub twin_data_byte_past_255 : Case
twin_data_byte_past_255 = record case {
    accounts = [ record account_0 { data_bytes = 256 ∷ account_data_0 }, account_1 ] }

pub twin_data_byte_past_255_refused : may_give_input twin_data_byte_past_255 ≡ false
twin_data_byte_past_255_refused = refl

abbrev pub twin_instruction_byte_past_255 : Case
twin_instruction_byte_past_255 = record case { instruction_data = 256 ∷ case.instruction_data }

pub twin_instruction_byte_past_255_refused : may_give_input twin_instruction_byte_past_255 ≡ false
twin_instruction_byte_past_255_refused = refl

abbrev pub twin_program_not_an_account : Case
twin_program_not_an_account = record case {
    program_id = [ 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 ] }

pub twin_program_not_an_account_refused : may_give_input twin_program_not_an_account ≡ false
twin_program_not_an_account_refused = refl

abbrev pub twin_hash_off_by_one : Case
twin_hash_off_by_one = record case {
    expected = serialized (record layout { buffer_xxh64 = 1234567890123456790 }) }

pub twin_hash_off_by_one_refused : gives_recorded_hash twin_hash_off_by_one ≡ false
twin_hash_off_by_one_refused = refl

abbrev pub twin_region_off_by_one : Case
twin_region_off_by_one = record case {
    expected = serialized (record layout {
      regions = [
        record { vm_address = 17179869184; size_bytes = 97; is_writable = true },
        record { vm_address = 17179869280; size_bytes = 3; is_writable = true },
        record { vm_address = 17179879523; size_bytes = 55; is_writable = true } ] }) }

pub twin_region_off_by_one_refused : gives_recorded_regions twin_region_off_by_one ≡ false
twin_region_off_by_one_refused = refl

abbrev pub twin_address_off_by_one : Case
twin_address_off_by_one = record case {
    expected = serialized (record layout {
      account_addresses = [
        record {
          key_address = 17179869201;
          owner_address = 17179869232;
          lamports_address = 17179869264;
          data_address = 17179869280;
          original_data_bytes = 3 } ] }) }

pub twin_address_off_by_one_refused : gives_recorded_addresses twin_address_off_by_one ≡ false
twin_address_off_by_one_refused = refl

abbrev pub twin_data_off_by_one : Case
twin_data_off_by_one = record case {
    expected = serialized (record layout { data_region_bytes = [ 8 ∷ drop 1 account_data_0 ] }) }

pub twin_data_off_by_one_refused : gives_data_region_bytes twin_data_off_by_one ≡ false
twin_data_off_by_one_refused = refl
```

`src/Case_fedcba9876543210fedcba9876543210fedcba98_8.antt`, a case that fails: the program is none of its accounts.

```antt
-- The case of serialization vector fedcba9876543210fedcba9876543210fedcba98_8.fix. It copies its data: never keep it.

from Conformance.Case use Account, Case, fails
from Conformance.Comparators use may_give_input
from Prim.Native.Nat use ℕ
from std.Bool use false
from std.List use List, [], ◌∷◌
from std.Path use refl, ◌≡◌

abbrev pub account_data_0 : List ℕ
account_data_0 = []

abbrev pub account_0 : Account
account_0 = record {
    address = [ 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1 ];
    lamports = 0;
    is_executable = false;
    owner = [ 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2 ];
    data_bytes = account_data_0 }

abbrev pub case : Case
case = record {
    program_id = [ 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2 ];
    accounts = [ account_0 ];
    instruction_accounts = [];
    instruction_data = [];
    has_account_pointers = false;
    expected = fails }

pub allowed : may_give_input case ≡ false
allowed = refl
```

## Known limits

- `hashed` passes two buffers whose XXH64 values collide, and it is the only claim on the buffer's bytes: `regions`
  and `addresses` say where they lie.
- `holds_data` shows that the model maps each account's own bytes, not that a validator does: no vector records the
  data after serialization (`data_region_bytes`, above).
- The registers at entry and the compute units are not recorded (`docs/vectors.md`), so no claim covers them.
- A run writes one project. A set whose input passes about 280 MB, the bound in ADR-0010, would need several, which
  this format does not yet name.
- No vector at the pin fails serialization (`docs/vectors.md`, Counts), so a case that fails is shown only by the
  writer's own tests.

## Sources

- ADR-0010 and its details: The design in full, sections Where each part lives, A case module, The twins and The
  command. `docs/vectors.md`, sections What the vectors hold and Serialization vectors. `verify/vectors/src/case.rs`.
- `firedancer-io/protosol` at `6b7c57d4dda4f0f54a1309878d8224df06e1ebab`, the commit of `verify/vectors/pins`:
  `proto/vm_serialization.proto`, `proto/instr.proto` and `proto/context.proto`, for the vector's field names.
- `anza-xyz/agave` at tag `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`:
  `program-runtime/src/serialization.rs`, `program-runtime/src/invoke_context.rs`,
  `transaction-context/src/instruction.rs` and `transaction-context/src/transaction.rs`, at the lines named above.
- `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: `rattle/logic/guarantees/src/Verified.antt`;
  `skills/antt/SKILL.md`; and in `antt/docs/`, `packaging.md`, `surface-syntax.md` and
  `elaborator/s2-lexing-layout-mixfix.md`, at the lines and sections named above.
