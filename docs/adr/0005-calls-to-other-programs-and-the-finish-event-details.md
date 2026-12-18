# ADR-0005 details: calls to other programs and the finish event

Tier of everything here: **T0**. AnTT at Rattle's pin accepts the text of section 2, which shows only that the
rows are well formed. Section 2.6 says which further check catches which kind of fault.

## Pins

| What | Pin |
|---|---|
| Rattle | commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`. Rattle paths below start at its `rattle/` folder; AnTT's at its `antt/` folder |
| Agave | tag `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`, GitHub's latest release when read. Every Agave `path:line` below is at this tag |
| Crates that Agave v4.5.0 pins in its `Cargo.lock`, fetched from crates.io and matched to its checksums | `solana-cpi` 3.1.0, `solana-address` 2.9.0, `solana-account-info` 3.1.1, `solana-sbpf` 0.27.0, `solana-program-entrypoint` 3.1.1, `spl-token-interface` 3.0.0, `solana-system-interface` 3.3.0 |

## Table A: Agave's numbers in the rows

| In the rows | Value | Source, Agave v4.5.0 unless a crate is named |
|---|---|---|
| `most_metas` | 255 | `MAX_ACCOUNTS_PER_INSTRUCTION`, `transaction-context/src/lib.rs:17`, checked at `program-runtime/src/cpi.rs:209` |
| `most_instruction_bytes` | 10,240 | `MAX_INSTRUCTION_DATA_LEN`, `transaction-context/src/lib.rs:18`, checked at `cpi.rs:215` |
| `most_signers` | 16 | `MAX_SIGNERS`, `cpi.rs:63`, checked at `cpi.rs:749` |
| `most_seeds` | 16 | `MAX_SEEDS`, `solana-address` 2.9.0 `src/lib.rs:60`, checked at `cpi.rs:761` |
| `longest_seed` | 32 | `MAX_SEED_LEN`, `solana-address` 2.9.0 `src/lib.rs:58`, checked at `src/syscalls.rs:417` |
| `growth_room` | 10,240 | `MAX_PERMITTED_DATA_INCREASE`, `solana-account-info` 3.1.1 `src/lib.rs:23`, asserted equal to `transaction-context/src/lib.rs:24` at `:45-48`; used at `cpi.rs:290-297` |
| `most_account_bytes` | 10,485,760 | `MAX_ACCOUNT_DATA_LEN`, `transaction-context/src/lib.rs:19`, checked at `transaction-context/src/transaction_accounts.rs:353` |
| `most_return_bytes` | 1,024 | `MAX_RETURN_DATA`, `solana-cpi` 3.1.0 `src/lib.rs:330`, checked at `syscalls/src/lib.rs:2122` |
| `key_offset`, `owner_offset`, `size_offset`, `data_offset` | 8, 40, 80, 88 | The order of writes in `program-runtime/src/serialization.rs:572-582` |
| A meta's four bytes | `u16`, `u8`, `u8` | `SolAccountMetaV2`, `cpi.rs:109-113` |
| The layout's 16 bytes for each position | ours | Section 6 |

## 1. What MIR sees

| Call | Operands | Sent | Filled | Reply |
|---|---|---|---|---|
| `invoke` | the callee program's position; a pointer and size each for the metas, the instruction data, the signer seeds and the layout; the input's pointer and size twice | metas, instruction data, seeds, layout, the whole input | the whole input | `0` with the new input, or the model's error (section 3, case 1) |
| `finish` | a pointer and size: the whole input | the whole input | nothing | `0` |
| `log` | a pointer and size | the message | nothing | `0` |
| `set_return_data` | a pointer and size | at most 1,024 bytes | nothing | `0` |
| `get_return_data` | a pointer and size for the room, and a pointer to 32 bytes | nothing | the room, and the program's id | the whole size of the return data |

- **Positions.** An account is named by its position in the program's own input, as Agave's
  `SolAccountMetaV2` names it (`program-runtime/src/cpi.rs:109-113`: a `u16` index, then `is_writable` and
  `is_signer` bytes). `sol_invoke_signed_v2`, which takes that form, is behind the feature `invoke_signed_v2`
  (`syscalls/src/lib.rs:330`, `:453-458`). The runtime routine below MIR would call
  `sol_invoke_signed_c` (`syscalls/src/lib.rs:450`) until that feature is active everywhere.
- **Seeds** are one flat buffer: a count of signers, then for each signer a count of seeds, then each
  seed's size and bytes. Agave's nested slices (`cpi.rs:734-777`) need a load for the list of signers and
  one more for each signer's list, and a row may make two loads at most (Rattle
  `logic/semantics/README.md:121`).
- **The layout** is 16 bytes for each position: the offset of the account's entry in the input, and the
  size of its data when the instruction began. Entries of a repeated account share one offset. The loader
  gives it as a read-only static (section 6). The input alone can't say where an account's room ends once
  the program has changed a size: Agave keeps the size at the instruction's start for that
  (`cpi.rs:271-275`, `:290-297`).
- **The input is passed twice**, as a `sends_bytes` and a `fills_bytes` of the same pointer and size, so a
  call is still one call, two events. The machine sends at the request and fills at the reply (Rattle
  `logic/semantics/machine/src/World.antt:190-209`, `:278-282`), filling each buffer whole and keeping the
  old bytes past what it received. The caller needs the right to write all of the input: the library's
  `invoke` takes the whole context by `&mut`. The routine aborts unless both operands are the input
  region, which the model allows as no reply (section 6).

## 2. The rows, as AnTT text

The rows take a 64-bit target, whose sizes are `u64` operands (`logic/semantics/language/src/Target.antt:76-77`).
They are four modules of a proposed `spec/solana` project, named here `RattleSolana`, whose project file mounts
Rattle's logic folders as they are, with no generated or built file. `antt check --no-cache src`, in the pinned
image, admits all 58 declarations, rejects none and finds no hole; the project lists no axiom. It enables AnTT's
native extensions `nat`, `char` and `string`, which are part of AnTT's trusted base: AnTT reported native code
answering in 1,881 kernel items of the check. Section 2.5 says why no change to Rattle's shapes is needed.

### 2.1 `Calls`: what each call sends, fills and may answer

```antt
-- What these rows claim of Agave is tier T0 until conformance vectors test it: ADR-0005.
-- What Solana's calls `invoke`, `set_return_data` and `get_return_data` send, fill and may answer.

from Prim.Native.Nat use min, suc, zero, ℕ, ◌%◌, ◌*◌, ◌+◌, ◌/◌
from RattleDenotation.Platform use Buffer, Event, Exchange, Footprint, replied
from RattleGuarantees.Calls use is_named
from RattleIntegers.Integer use negsuc, pos
from RattleLanguage.Options use all, any, bind, only_if, without
from RattleLanguage.Syntax use u32, u64
from RattleLanguage.Value use Pointer, Value, int, ptr
from native.Bool use eqb, leb, ltb
from native.List use drop, get_or, length, take
from std.Bool use Bool, cond, false, not, true, ◌&&◌, ◌||◌
from std.List use List, [], map, ◌∷◌
from std.Option use Option, none, some

-- ---- Agave's numbers, with their sources in table A of the details

abbrev pub most_metas : ℕ
most_metas = 255

abbrev pub most_instruction_bytes : ℕ
most_instruction_bytes = 10240

abbrev pub most_signers : ℕ
most_signers = 16

abbrev pub most_seeds : ℕ
most_seeds = 16

abbrev pub longest_seed : ℕ
longest_seed = 32

-- How far an account's data may grow in one instruction, past its size when the instruction began.
abbrev pub growth_room : ℕ
growth_room = 10240

abbrev pub most_account_bytes : ℕ
most_account_bytes = 10485760

abbrev pub most_return_bytes : ℕ
most_return_bytes = 1024

-- Where an account's fields sit in its entry of the input.
abbrev pub key_offset : ℕ
key_offset = 8

abbrev pub owner_offset : ℕ
owner_offset = 40

abbrev pub size_offset : ℕ
size_offset = 80

abbrev pub data_offset : ℕ
data_offset = 88

-- ---- Reading what a call sends

-- A little-endian number of `size` bytes from `offset`. A missing byte reads as 0.
abbrev pub number_at : (bytes : List ℕ) (offset size : ℕ) → ℕ
number_at _ _ zero = 0
number_at bytes offset (suc size) = get_or bytes offset 0 + 256 * number_at bytes (suc offset) size

abbrev pub bytes_at : (bytes : List ℕ) (offset size : ℕ) → List ℕ
bytes_at bytes offset size = take size (drop offset bytes)

abbrev pub same_bytes : List ℕ → List ℕ → Bool
same_bytes [] [] = true
same_bytes (a ∷ left) (b ∷ right) = eqb a b && same_bytes left right
same_bytes _ _ = false

abbrev pub buffer_at : Pointer → (size : ℕ) → Buffer
buffer_at start size = record { start = start; size = size }

-- ---- The loader's layout: 16 bytes for each position of the input, in a read-only static

pub record Place : Type 0 where
  pub start : ℕ  -- the offset of the account's entry, the same for every position that repeats it
  pub original_size : ℕ  -- the size of its data when the instruction began

abbrev pub place_of : (layout : List ℕ) (position : ℕ) → Place
place_of layout position = record {
  start = number_at layout (position * 16) 8;
  original_size = number_at layout (position * 16 + 8) 8;
}

abbrev pub positions_in : (layout : List ℕ) → ℕ
positions_in layout = length layout / 16

abbrev pub key_of : (input : List ℕ) → Place → List ℕ
key_of input it = bytes_at input (it.start + key_offset) 32

-- ---- The callee's accounts, four bytes each as in `SolAccountMetaV2`

pub record Meta : Type 0 where
  pub position : ℕ
  pub is_writable : ℕ
  pub is_signer : ℕ

abbrev pub meta_of : (low high writable signer : ℕ) → Meta
meta_of low high writable signer =
    record { position = low + 256 * high; is_writable = writable; is_signer = signer }

abbrev pub metas_in : (bytes : List ℕ) → List Meta
metas_in (low ∷ high ∷ writable ∷ signer ∷ rest) = meta_of low high writable signer ∷ metas_in rest
metas_in _ = []

abbrev pub is_meta : (positions : ℕ) → Meta → Bool
is_meta positions it = leb it.is_writable 1 && leb it.is_signer 1 && ltb it.position positions

abbrev pub places_of : (layout : List ℕ) → List Meta → List Place
places_of layout = map λ (it : Meta). place_of layout it.position

-- ---- Signer seeds: a count of signers, then for each a count of seeds, then each seed's size
-- and bytes

abbrev pub after_seeds : (count : ℕ) (bytes : List ℕ) → Option (List ℕ)
after_seeds zero bytes = some bytes
after_seeds (suc _) [] = none
after_seeds (suc count) (size ∷ rest) =
    cond (leb size longest_seed && leb size (length rest)) (after_seeds count (drop size rest)) none

abbrev pub after_signers : (count : ℕ) (bytes : List ℕ) → Option (List ℕ)
after_signers zero bytes = some bytes
after_signers (suc _) [] = none
after_signers (suc count) (seeds ∷ rest) =
    cond (leb seeds most_seeds) (bind (after_seeds seeds rest) λ left. after_signers count left) none

abbrev pub are_seeds : (bytes : List ℕ) → Bool
are_seeds [] = false
are_seeds (signers ∷ rest) =
    leb signers most_signers && elim (after_signers signers rest) [ some [] ↦ true | _ ↦ false ]

-- Two different entries named in one call show different keys, so no two of them name one account.
-- An entry's key may still not be its own: Agave finds an account by the key it reads, and passes an
-- executable one unchecked, so a claim reads keys from the request.
abbrev pub keys_apart : (input : List ℕ) → List Place → Bool
keys_apart _ [] = true
keys_apart input (first ∷ rest) =
    all
      (λ (other : Place).
        eqb other.start first.start || not (same_bytes (key_of input other) (key_of input first)))
      rest
    && keys_apart input rest

-- ---- invoke

-- The test of an invoke's arguments: the program's position lies in the layout, and the input is
-- sent and filled at one size. The row and the signature both use it.
abbrev pub passes_invoke : (argument : ℕ → ℕ) → Bool
passes_invoke argument = ltb (argument 0) (argument 4 / 16) && eqb (argument 5) (argument 6)

-- The program's position; a pointer and a size for each of the metas, the instruction data, the
-- seeds and the layout; and the input twice, once sent and once filled.
abbrev pub invoke_footprint : List Value → Option Footprint
invoke_footprint
    [ int u32 (pos program), ptr metas, int u64 (pos metas_size), ptr instruction,
      int u64 (pos instruction_size), ptr seeds, int u64 (pos seeds_size), ptr layout,
      int u64 (pos layout_size), ptr sent_input, int u64 (pos sent_size), ptr filled_input,
      int u64 (pos filled_size) ] =
    let arguments =
      [ program, metas_size, instruction_size, seeds_size, layout_size, sent_size, filled_size ] in
    only_if (passes_invoke λ index. get_or arguments index 0) (record {
      arguments = arguments;
      sent = [ buffer_at metas metas_size, buffer_at instruction instruction_size,
          buffer_at seeds seeds_size, buffer_at layout layout_size, buffer_at sent_input sent_size ];
      filled = [ buffer_at filled_input filled_size ];
    })
invoke_footprint _ = none

-- What the program has to get right of what it sends, or the call is undefined. Agave refuses bad
-- flags, too many metas or bytes and bad seeds, and reads every named key, but never sees the layout
-- or the positions and never checks that the keys are distinct.
abbrev pub accepts_invoke : (sent : List (List ℕ)) → Bool
accepts_invoke [ metas, instruction, seeds, layout, input ] =
    let named = metas_in metas in
    eqb (length metas % 4) 0
    && leb (length named) most_metas
    && all (is_meta (positions_in layout)) named
    && leb (length instruction) most_instruction_bytes
    && are_seeds seeds
    && eqb (length layout % 16) 0
    && keys_apart input (places_of layout named)
accepts_invoke _ = false

abbrev pub is_between : (low high offset : ℕ) → Bool
is_between low high offset = leb low offset && ltb offset high

-- The owner, lamports, size and data of an account that the callee may write.
abbrev pub is_writable_part : Place → (offset : ℕ) → Bool
is_writable_part it offset =
    is_between (it.start + owner_offset) (it.start + data_offset + it.original_size + growth_room)
      offset

-- The room past a named account's data, as its size was sent. Agave may zero it or map it anew.
abbrev pub is_spare_part : (input : List ℕ) → Place → (offset : ℕ) → Bool
is_spare_part input it offset =
    is_between (it.start + data_offset + number_at input (it.start + size_offset) 8)
      (it.start + data_offset + it.original_size + growth_room) offset

-- Two lists of one length that agree wherever `may_differ` is false.
abbrev pub agree_except : (may_differ : ℕ → Bool) (offset : ℕ) (older newer : List ℕ) → Bool
agree_except _ _ [] [] = true
agree_except may_differ offset (a ∷ older) (b ∷ newer) =
    (eqb a b || may_differ offset) && agree_except may_differ (suc offset) older newer
agree_except _ _ _ _ = false

-- A size that the call changed stays within the account's room. Agave writes back no size that it
-- leaves alone, and skips an executable account whatever size the program stored in it.
abbrev pub size_fits : (older newer : List ℕ) → Place → Bool
size_fits older newer it =
    let before = number_at older (it.start + size_offset) 8 in
    let size = number_at newer (it.start + size_offset) 8 in
    eqb size before || (leb size (it.original_size + growth_room) && leb size most_account_bytes)

-- The filled input differs from the sent one only in accounts that some meta makes writable, and
-- in the spare room of named accounts, and each changed size stays within its account's room.
abbrev pub is_written_back : (sent received : List (List ℕ)) → Bool
is_written_back [ metas, _, _, layout, input ] [ newer ] =
    let named = places_of layout (metas_in metas) in
    let writable = places_of layout (without (λ (it : Meta). eqb it.is_writable 0) (metas_in metas)) in
    let may_differ : ℕ → Bool = λ offset.
      any (λ (it : Place). is_writable_part it offset) writable
      || any (λ (it : Place). is_spare_part input it offset) named in
    agree_except may_differ 0 input newer && all (size_fits input newer) writable
is_written_back _ _ = false

-- A success answers 0 and writes back what `is_written_back` allows. A failed call never replies.
-- The error that fills nothing is the reply that every row has to allow, and no validator gives it.
abbrev pub invoke_allows : Exchange → Bool
invoke_allows call = elim call.result [
  | pos code ↦ eqb code 0 && is_written_back call.request.sent call.received
  | negsuc code ↦ eqb code 0 && eqb (length call.received) 0
]

-- ---- Return data

abbrev pub is_short_return : (sent : List (List ℕ)) → Bool
is_short_return sent = leb (length (get_or sent 0 [])) most_return_bytes

-- The return data as the trace fixes it, from `some []` at the instruction's start: a
-- `set_return_data` makes it `some` of what was sent, and an invoke's reply makes it `none`, unknown.
abbrev pub return_data_after : (known : Option (List ℕ)) → List Event → Option (List ℕ)
return_data_after known [] = known
return_data_after known (replied _ call ∷ rest) =
    return_data_after
      (cond (is_named "set_return_data" call.request.name) (some (get_or call.request.sent 0 []))
        (cond (is_named "invoke" call.request.name) none known))
      rest
return_data_after known (_ ∷ rest) = return_data_after known rest

-- A pointer and a size for the room, then a pointer to 32 bytes for the program's id.
abbrev pub return_footprint : List Value → Option Footprint
return_footprint [ ptr room_start, int u64 (pos room), ptr id_start ] =
    some (record {
      arguments = [ room ];
      sent = [];
      filled = [ buffer_at room_start room, buffer_at id_start 32 ];
    })
return_footprint _ = none

-- Agave copies the first `room` bytes at most, and writes the id only if it copied some.
abbrev pub copies_some : (room size : ℕ) (received : List (List ℕ)) → Bool
copies_some room size [ copied, id ] =
    eqb (length copied) (min room size)
    && cond (eqb (min room size) 0) (eqb (length id) 0) (eqb (length id) 32)
copies_some _ _ _ = false

-- The answer is the whole size of the return data, which may exceed what was copied. An answer of
-- 0 that fills nothing is the reply that every row has to allow.
abbrev pub get_return_allows : List Event → Exchange → Bool
get_return_allows trace call =
    let room = get_or call.request.arguments 0 0 in
    elim call.result [
      | pos size ↦
          (eqb size 0 && eqb (length call.received) 0)
          || (leb size most_return_bytes && copies_some room size call.received
              && elim (return_data_after (some []) trace) [
                | some held ↦
                    eqb size (length held) && same_bytes (get_or call.received 0 []) (take room held)
                | none ↦ true
              ])
      | negsuc _ ↦ false
    ]
```

`number_at` does for any size what `first_word` does for four bytes in
`logic/linux/calls/src/SystemCalls.antt:164-167`; Rattle's logic has no reader of a little-endian number
from a `List ℕ` that the rows could import instead. `data` is a reserved word of AnTT
(`antt/crates/antt-text/src/lexer.rs:202-203`), so the rows never use it as a name.

### 2.2 `Table`: the rows

```antt
-- What these rows claim of Agave is tier T0 until conformance vectors test it: ADR-0005.
-- The rows of Solana's calls that this decision defines.

mod Table {𝓁} where
from Prim.Native.String use String
from RattleDenotation.Platform use SystemCall
from RattleGuarantees.Calls use is_named
from RattleIntegers.Integer use negsuc, pos
from RattleSolana.Calls use
    accepts_invoke, get_return_allows, invoke_allows, invoke_footprint, is_short_return,
    return_footprint
from RattleStatements.Linking.Bare {𝓁} use no_buffer, silent_report
from std.Bool use cond, false, true, ◌||◌
from std.Option use Option, none, some
from std.Path use refl

abbrev pub invoke_row : SystemCall
invoke_row = record {
  header = λ _. no_buffer;
  list = λ _ _. no_buffer;
  footprint = λ _ _. invoke_footprint;
  accepts = accepts_invoke;
  exits = false;
  allows = λ _ call. invoke_allows call;
  can_answer = λ _ _. (negsuc 0, refl, refl);
}

-- Bare's row sends one buffer, fills nothing and answers 0, as `finish` and `log` do. This one
-- also refuses more than 1,024 bytes.
abbrev pub set_return_row : SystemCall
set_return_row = record silent_report { accepts = is_short_return }

abbrev pub get_return_row : SystemCall
get_return_row = record {
  header = λ _. no_buffer;
  list = λ _ _. no_buffer;
  footprint = λ _ _. return_footprint;
  accepts = λ _. true;
  exits = false;
  allows = get_return_allows;
  can_answer = λ _ _. (pos 0, refl, refl);
}

-- `report`, `exit` and Solana's other calls still need rows.
abbrev pub solana_calls : (name : String) → Option SystemCall
solana_calls name =
    cond (is_named "invoke" name) (some invoke_row)
      (cond (is_named "finish" name || is_named "log" name) (some silent_report)
        (cond (is_named "set_return_data" name) (some set_return_row)
          (cond (is_named "get_return_data" name) (some get_return_row) none)))
```

`finish`, `log` and `set_return_data` reuse Bare's `silent_report`, which sends one buffer through
`its_text`, fills nothing and answers 0 (`logic/statements/src/Linking/Bare.antt:22-48`). `Bare` takes a
level, as `logic/statements/tests/src/System/Reports.antt:44` imports it, so `Table` takes one too and
`Calls` stays without. The other rows follow `fallible` in
`logic/semantics/machine/tests/src/Linux.antt:25-35`, whose `can_answer` is the same error that fills nothing.

### 2.3 `Signatures`: what a crate assumes

```antt
-- What these rows claim of Agave is tier T0 until conformance vectors test it: ADR-0005.
-- What a crate assumes of these calls. The link checks it against `solana_calls`.

from RattleSolana.Calls use accepts_invoke, is_short_return, passes_invoke
from RattleSpecs.SystemCalls use
    CallSignature, fills_bytes, fills_struct, returns_number, returns_word, sends_bytes, starts_as,
    takes_u32
from std.Bool use true
from std.List use [], ◌∷◌
from std.Option use some

-- The input is passed twice, sent and then filled. `starts_as` makes the caller show
-- `accepts_invoke` of what it sends; `passes_invoke` is the test of its arguments.
abbrev pub invoke_signature : CallSignature
invoke_signature =
    returns_number
      [ starts_as accepts_invoke, takes_u32, sends_bytes, sends_bytes, sends_bytes, sends_bytes,
        sends_bytes, fills_bytes ]
      passes_invoke
      (some 1)

-- `finish` and `log`: one buffer sent, and an answer below 1.
abbrev pub sends_one : CallSignature
sends_one = returns_number [ sends_bytes ] (λ _. true) (some 1)

abbrev pub set_return_signature : CallSignature
set_return_signature = returns_number [ starts_as is_short_return, sends_bytes ] (λ _. true) (some 1)

-- Nothing is known of the answer, which may exceed the bytes copied.
abbrev pub get_return_signature : CallSignature
get_return_signature = returns_word [ fills_bytes, fills_struct 32 ] (λ _. true)
```

Worked by hand, not checked: with these signatures each field of `HasCallAs`
(`logic/specs/src/SystemCalls.antt:625-642`) has a short proof.
- `footprint_of` of the eight arguments of `invoke` (`:219-269`) gives arguments
  `[ program, metas, instruction, seeds, layout, input, input ]` by size, the five buffers sent and the
  input filled: `invoke_footprint`'s record. The argument test (`:271-273`) is `passes_invoke`, which
  `invoke_footprint` uses too, so the row is defined wherever the signature is.
- `HasForms` of `starts_as accepts_invoke` is `accepts_invoke sent ≡ true` (`:571`); `fills_bytes` takes no
  sent buffer (`:572`).
- A reply that `invoke_allows` allows has result `0`, below the limit 1, or `-1`, which `IsAnswer` takes as
  an error below 4095 (`:600-604`); `FitsBuffers` of a count of 0 holds of any buffers (`:578-598`).
- `get_return_signature` is `returns_word`, of whose answer nothing is known (`:605`), since Agave's
  answer may exceed the bytes it copied.

The `by_updating` regrouping that a crate's proof of an invoke needs, from the input sent to the input filled
(`logic/sep/src/Operations/SystemCalls.antt:258`), is worked by hand as well. Both stay T0 until the
`HasCallAs` proofs are written, which can be once the link takes Solana's signatures.

What a crate learns from a reply is only what `IsAnswer` says: a crate can't import the table, so it must
handle `-1` from `invoke` and any error from `finish`, though the rows never give the latter.

### 2.4 `Finishing`: what every claim implies, and what it reads of an invoke

```antt
-- What these rows claim of Agave is tier T0 until conformance vectors test it: ADR-0005.
-- What every program's claim on Solana has to imply, and what a claim reads of an invoke.

from Prim.Native.Nat use ℕ
from RattleDenotation.Platform use Event, Exchange, replied, requested
from RattleGuarantees.Calls use calls_of, is_named
from RattleGuarantees.Guarantee use Claim
from RattleLanguage.Options use any
from RattleSolana.Calls use key_of, place_of
from native.List use get_or
from std.Bool use Bool, cond, false, not, true
from std.List use List, [], ◌∷◌
from std.Path use ◌≡◌

abbrev pub is_finish : Exchange → Bool
is_finish call = is_named "finish" call.request.name

abbrev pub is_request : Event → Bool
is_request (requested _ _) = true
is_request _ = false

-- Once a finish has replied, the program asks nothing more.
abbrev pub asks_nothing_after_finish : List Event → Bool
asks_nothing_after_finish [] = true
asks_nothing_after_finish (replied _ call ∷ rest) =
    cond (is_finish call) (not (any is_request rest)) (asks_nothing_after_finish rest)
asks_nothing_after_finish (_ ∷ rest) = asks_nothing_after_finish rest

abbrev pub last_is_finish : List Exchange → Bool
last_is_finish [] = false
last_is_finish (call ∷ []) = is_finish call
last_is_finish (_ ∷ rest) = last_is_finish rest

-- A program's claim says that nothing is asked after a finish, and that a success ends with one.
pub record EndsByFinish {κ μ} (claim : Claim {κ, μ}) : Type (κ ⊔ μ) where
  pub always : (events : List Event)
      → claim.always events → asks_nothing_after_finish events ≡ true
  pub ensures : (events : List Event)
      → claim.ensures 0 events → last_is_finish (calls_of events) ≡ true

-- The program an invoke calls: the key that the request's input shows at the program's position.
abbrev pub callee_of : Exchange → List ℕ
callee_of call = elim call.request.sent [
  | [ _, _, _, layout, input ] ↦ key_of input (place_of layout (get_or call.request.arguments 0 0))
  | _ ↦ []
]
```

Plain sentence for `EndsByFinish`: whatever the program's contract allows, it never asks for anything once
a finish has replied, and if it ends with status 0 its last completed call is a finish. The verdict for
Solana would be Rattle's `IsVerified` (`logic/guarantees/src/Verified.antt:50-58`) with `solana_calls`,
together with `EndsByFinish` of the claim for every input. Since a claim's `ensures` covers both returning
from `main` and exiting (`logic/guarantees/src/Guarantee.antt:59-67`), a proved program can't succeed
without a finish either way.

### 2.5 Why Rattle's shapes need no new parameter

A call may send and fill the same bytes as it is:
- `footprint_of` (`logic/specs/src/SystemCalls.antt:223-230`, `:268-269`) puts a `sending` buffer in `sent`
  and a `filling` one in `filled`, so passing the input to both gives what one parameter of both kinds would.
- Nothing refuses a sent buffer that overlaps a filled one: `keeps_apart` (`:306-310`) restricts only calls
  that are polled or that read a size late, and neither `MayLend`, `HasForms` and `FitsBuffers` (`:131-146`,
  `:559-572`, `:578-598`) nor `HasFootprint` and `CallableAs` (`logic/sep/src/State/Calls.antt:81-82`,
  `:186-190`) look at overlaps.
- Rattle's rule for any call regroups what was sent into what may be filled: "The request reads what is
  loaded and sent, so the reply may fill the same bytes" (`logic/sep/src/Operations/SystemCalls.antt:258`).
  With a whole share, a buffer's `outgoing` and `incoming` are the same `bytes_at whole`
  (`logic/sep/src/State/Buffers.antt:151-158`).
- `std` already lends one buffer both ways, in its `updates` role
  (`library/std/proofs/System/Linux/Rule.antt:137-160`).

A new parameter would only add a patch to carry. Its clause in Linux's `kinds_for` would also need care:
one kind for two operands breaks `first_and_rest` (`logic/linux/host/src/Proofs.antt:87-95`), `are_paths`
and `fits_buffers`. The one Rattle change that remains is the link's: generated linking imports Linux's
signature table (`logic/generated/src/Linking.antt:33`, `:144-151`), and so does the prelude that judges call
names (`logic/generated/src/Prelude/CallNames.antt:12-13`, `IsKnownCall` at `:34-42`).

### 2.6 What each check catches

| Check | Catches | Here |
|---|---|---|
| AnTT checks the rows | A fault of typing or scope, and an `allows` that refuses the reply its own `can_answer` gives | Done: 58 declarations admitted |
| A `HasCallAs` proof for each signature | A signature that drifts from its row: an operand short, a test or footprint that differs, an answer the crate is told about that the row never gives | Worked by hand, T0 |
| Conformance vectors (RQ-VER-023) | A row stricter than Agave: a reply Agave gives that the row refuses | None yet; section 3 lists the cases |
| Negative examples, replies a row must refuse | A row looser than meant: a window one byte too wide, a dropped conjunct, a test turned the wrong way | None yet |

A fault that only loosens a row passes AnTT and every vector, so only negative examples find it. A row too
loose is still true of Agave, but it lets a claim say less than it seems to.

## 3. The cases, each worked by hand

"No reply" means the model's run waits in the call forever. Rattle lets any call wait forever: which calls
block is not modelled (`logic/semantics/README.md:14`, `:114`). It is how the model says that Agave failed
the whole instruction. A run in which Agave aborts has the same trace as a model run that waits, so every
`always` clause that holds of the model holds of it; and no `ensures` applies, as neither ends with a finish.

That argument needs the other direction too: every reply Agave gives to a call that succeeds must be one
that `invoke_allows` allows. Checked by hand against each account that Agave treats apart:
- **Executable** accounts that a meta names are skipped, whatever they hold: no update, no write-back and no
  pointer check (`cpi.rs:1202-1209`). Their bytes come back as sent, and `size_fits` asks nothing of a size
  that the call left alone, even one past the account's room.
- **Repeated** accounts are written back once (`cpi.rs:1188-1192`); their positions share one window.
- Accounts **read-only for the callee** get the caller's changes and no write-back (`cpi.rs:1027-1040`,
  `:1057-1066`); only their spare room may change.
- **Writable** accounts get owner, lamports, size and data, and zeroes past a shrink (`cpi.rs:1400-1471`),
  all inside the window. A changed size passed both room checks, or the call failed (`cpi.rs:1409-1416`;
  `transaction_accounts.rs:352-355`).
- Accounts **not named**, the callee program's account, and the instruction data and program id in
  the input are never written.

**This is complete only as far as reading has gone.** The rows stay T0 until the conformance vectors
(RQ-VER-023) run them, and those vectors must include at least:
- a meta that makes an executable account writable, with a size field inside and past its room;
- one account twice in the input, twice in the metas with different flags, and two entries made to show
  one key, an executable account's among them;
- sizes at each window's edge: unchanged, shrunk to 0, grown by exactly 10,240, and grown by 10,241;
- a read-only named account that the caller shrank before the call, and one whose owner it changed;
- a callee that changes an owner, as the system program's `Assign` does;
- each setting of `virtual_address_space_adjustments` and `account_data_direct_mapping`;
- `get_return_data` with no room, with less room than the data, and after a nested call.

| # | Case | Agave v4.5.0 | Model |
|---|---|---|---|
| 1 | The callee fails | `process_instruction` returns its error (`program-runtime/src/invoke_context.rs:599-610`); `cpi_common` passes it up with `?` (`cpi.rs:1044-1045`); the caller's VM stops with it as the instruction's error (`program-runtime/src/vm.rs:478-482`); the caller's accounts are not read back (`vm.rs:509`). The caller never sees an error | No reply. `can_answer` makes every row allow, for every request, a reply that fills nothing with an `i32` result (Rattle `logic/semantics/denotation/src/Platform.antt:66-69`). Two choices fit: `0` with the input unchanged, which Agave gives when the callee changes nothing, and `-1`, which no validator gives. The rows here carry no callee's specification, so `invoke_allows` already allows a success with no effect for every request, and the choice changes nothing yet. It matters once a row states what a given callee writes back on success: with `0` forced for every request, that row would also have to allow a success with no effect for that callee, and no claim resting on the specification could be proved. `-1` leaves such a row free. The library answers `-1` with `exit(1)`, which the backend compiles to Agave's `abort` (`syscalls/src/lib.rs:700-713`) |
| 2 | An account passed twice | In the input: a later entry is 8 bytes naming the earlier position (`program-runtime/src/serialization.rs:594-597`). In one call: Agave keeps one callee account, joins the flags with "or" (`invoke_context.rs:432-442`), skips the repeat (`cpi.rs:1188-1192`) and writes back once | The layout gives both positions one start, so they share one window. The account counts as writable if any meta that names it is, as with Agave's "or" |
| 3 | An account's data grows during the call | The callee may grow it to its size at the instruction's start plus 10,240 bytes (`cpi.rs:290-297`, `:1409-1416`) and at most 10 MiB (`transaction-context/src/transaction_accounts.rs:352-355`); beyond that the instruction fails. A shrink zeroes the bytes that were in use (`cpi.rs:1294-1311`, `:1426-1431`); the size is written to the input (`cpi.rs:1446-1457`) | `size_fits` bounds the new size by both limits; every byte of the data and its room may change. The layout's `original_size` gives the limit, since the input's own size field may have changed |
| 4 | A call back into the caller | Allowed only if the caller calls itself directly; a program anywhere else on the stack is refused with `ReentrancyNotAllowed` (`invoke_context.rs:251-269`) | Not modelled. Agave fails the instruction, which the model allows as no reply; the model also allows a success that Agave never gives, so it is looser. A program that calls itself starts a new run, whose guarantee is its own |
| 5 | Signer seeds for a program address | Every set of seeds is turned into an address of the calling program, at most 16 sets (`cpi.rs:63`, `:749`), at most 16 seeds of at most 32 bytes (`cpi.rs:761`; `solana-address` 2.9.0 `src/lib.rs:58-60`, `src/syscalls.rs:414-418`); any failure, an address on the curve included (`src/syscalls.rs:434-435`), fails the call (`cpi.rs:770-771`). An account may sign for the callee if it signs for the caller or is one of those addresses (`invoke_context.rs:369-377`) | `accepts_invoke` makes the limits the program's to keep. The seeds are in the request, so a claim can name them. Whether they give a valid address is not modelled: a bad set means no reply |
| 6 | The call-depth limit | At most 5 instructions are on the stack, so 4 nested calls (`program-runtime/src/execution_budget.rs:8`; 9 and 8 with SIMD-0268, `:10`), checked at `transaction-context/src/transaction.rs:602-604`; the trace of a transaction holds 64 instructions at most (`transaction-context/src/lib.rs:26`, `transaction.rs:562-582`) | Not modelled: any invoke may never reply. The 64-frame limit on a program's own function calls (`execution_budget.rs:24`) is the backend's, not this row's |
| 7 | Writable and signer privileges | A flag above 1 is refused (`cpi.rs:843-847`); writable needs writable in the caller, signer needs signer in the caller or a seed address (`invoke_context.rs:363-377`); only accounts writable for the callee are written back (`cpi.rs:1250`, `:1057-1066`); executable accounts are skipped (`cpi.rs:1202-1209`) | Flags above 1 are undefined. The flags the program sends are what Agave uses, and they are in the trace. Escalation is not modelled: no reply. Only accounts some meta makes writable may change beyond their spare room, and an executable one among them may come back with any size it was sent with. The input's own flag bytes are writable memory that Agave ignores, so the row never reads them |
| 8 | Return data | Each instruction starts with empty return data set to its program (`invoke_context.rs:669-670`). A program sets at most 1,024 bytes, or fails the instruction (`syscalls/src/lib.rs:2103-2140`). A read copies at most the room it is given, writes the program's id only if it copied some bytes, and answers the whole size, which may exceed what it copied (`syscalls/src/lib.rs:2145-2189`, `:2161-2162`, `:2184-2188`) | Not part of `invoke`. `set_return_data` is a fourth output, with Bare's row and a limit of 1,024 bytes that is the program's to keep. `get_return_allows` answers the size and copies the bytes that the trace fixes: none at the start, what the program set, or anything once an invoke has replied since. The reply that `can_answer` forces is `0` with nothing filled |
| 9 | Compute units the callee spends | One meter for the whole transaction (`invoke_context.rs:734-738`): the call costs 946 units (`cpi.rs:994`, `execution_budget.rs:21`) and a unit per 250 bytes moved (`execution_budget.rs:239`, `cpi.rs:1130-1135`, `:1241-1244`), and the callee spends from the same budget. When it runs out, the instruction fails | Not modelled. Any invoke may never reply, and the program may stop at any instruction when its budget is gone, which no event shows |
| 10 | The callee's logs | Go to the transaction's log, with Agave's own lines around them (`invoke_context.rs:672`) | Not in the caller's trace. A program's `log` events are only its own calls |

## 4. Three calls, step by step

Offsets follow Agave's serialization without `virtual_address_space_adjustments` (`serialization.rs:510-606`,
`:146-159`): the count of accounts takes 8 bytes; an entry is a marker, three flags and 4 bytes of padding,
the key at 8, the owner at 40, the lamports at 72, the size at 80, the data at 88, then 10,240 bytes of room,
padding to 8 bytes, and the rent epoch. So an entry with `s` bytes of data takes
`10336 + s + (8 - s % 8) % 8` bytes. The loader owns this layout (ADR-0001); the row reads only the layout
table, so it does not depend on these sums.

### 4.1 An SPL token transfer, signed by the user

The input: position 0 the user, a signer with no data; 1 the user's token account and 2 the vault's, both
writable, 165 bytes each; 3 the token program, with `D` bytes of data. The layout is
`(8, 0), (10344, 165), (20848, 165), (31352, D)`. A token account's amount is 8 bytes at offset 64 of its
data (`spl-token-interface` 3.0.0 `src/state.rs:133-140`). `Transfer` is tag 3 and a `u64` amount; its accounts
are the source and destination, writable, and the owner, signing (`src/instruction.rs:88-108`, `:576-584`).

1. The program sends 100 tokens: `invoke(3, metas, instruction, seeds, layout, input, input)` with metas
   `[1,0,1,0, 2,0,1,0, 0,0,0,1]`, instruction data `[3, 100,0,0,0,0,0,0,0]`, seeds `[0]` and the 64-byte layout.
2. `invoke_footprint` checks that 3 is below 64 / 16 and that the input's two sizes agree, and gives
   arguments `[3, 12, 9, 1, 64, N, N]`, five sent buffers and one filled, the input.
3. `accepts_invoke`: 12 bytes is three metas; flags at most 1; positions 1, 2, 0 below 4; 9 bytes of
   instruction data; seeds `[0]` is no signer; the keys at 10352, 20856 and 16 differ. The request event is
   logged.
4. Below MIR, the routine checks that both input operands are the input region and the layout is the
   layout static, builds `SolInstruction` (`cpi.rs:74-80`) whose program id is the key at 31360, three
   `SolAccountMeta` (`cpi.rs:85-89`) and three `SolAccountInfo` (`cpi.rs:94-104`) in its own frame, and calls
   `sol_invoke_signed_c`.
5. Agave reads the instruction (`cpi.rs:829-866`), finds no seeds, lets the token program be called
   (`cpi.rs:238-261`), builds the callee's accounts (`invoke_context.rs:398-491`), checks privileges
   (`invoke_context.rs:332-395`), checks each account info's pointers (`cpi.rs:488-514`), and copies the
   caller's lamports, data and owner into the callee's view (`cpi.rs:1027-1040`).
6. The token program moves 100 from the source to the destination. Agave writes back accounts 1 and 2:
   lamports and owner (`cpi.rs:1400-1401`), size unchanged, data (`cpi.rs:1460-1471`).
7. The reply has result 0 and one new input, which differs from the sent one at bytes 10496..10503 and
   21000..21007. Both lie in the writable parts of positions 1 (`10384..20836`) and 2 (`20888..31340`); sizes
   stay 165. Position 0 is named but not writable: only its spare room, bytes 96 to 10335, could have
   changed, and none did. `invoke_allows` allows the reply.
8. The library sees 0 and goes on. Later `finish(input)` sends the final input, the reply is 0, and `main`
   returns 0. `callee_of` reads the key at 31360 of the request's input: the token program only if the
   program checked that key before calling, which a claim such as "only calls the token program" needs.

### 4.2 A system transfer signed by a program address

The input: 0 the user, writable, no data; 1 the vault, an address of this program with seeds `"vault"` and
one bump byte `b`, owned by the system program, writable, no data, not a signer; 2 the system program, `D2`
bytes. The layout is `(8, 0), (10344, 0), (20680, D2)`. `Transfer` is the third instruction of the system
program, with the funding account writable and signing and the recipient writable
(`solana-system-interface` 3.3.0 `src/instruction.rs:93-124`).

1. `invoke(2, metas, instruction, seeds, layout, input, input)` with metas `[1,0,1,1, 0,0,1,0]`, instruction
   data `[2,0,0,0, 64,66,15,0,0,0,0,0]` for 1,000,000 lamports, and seeds
   `[1, 2, 5, 118,97,117,108,116, 1, b]`: one signer, two seeds, `"vault"` and `[b]`. The 4-byte tag assumes
   the bincode-compatible encoding that Agave decodes (`programs/system/src/system_processor.rs:324`); a
   conformance vector must confirm those 12 bytes before code relies on them.
2. `invoke_footprint`: 2 is below 48 / 16. `accepts_invoke`: two metas; one signer of two seeds of 5 and 1
   bytes; the keys at 16 and 10352 differ.
3. Agave turns the seeds into an address of the calling program (`cpi.rs:1006-1012`, `:770-771`). Account 1
   may sign because its key is that address (`invoke_context.rs:369-377`); both accounts are writable in
   the caller.
4. The system program checks that the vault signs (`system_processor.rs:252-259`), holds no data (`:224-227`)
   and has the lamports (`:228-235`), then moves them (`:238-241`).
5. Agave writes back both accounts. The reply's input differs only in the lamports at 10416..10423 and
   80..87, inside the writable parts `10384..20671` and `48..10335`; sizes stay 0. `invoke_allows` allows it.
6. The seeds and the vault's position are in the request. A claim can say that the program signs only with
   `"vault"` and its bump, and only for calls to the system program's `Transfer` out of position 1.

### 4.3 A call that fails

As in 4.1, but the program sends 1,000,000,000 tokens and the source holds 50.

1. The request is logged exactly as in 4.1, with the larger amount.
2. The token program refuses with its error `InsufficientFunds` (`spl-token-interface` 3.0.0
   `src/error.rs:17-19`). Agave passes the error up (`invoke_context.rs:599-610`, `cpi.rs:1044-1045`), stops the
   caller with it (`vm.rs:478-482`) and does not read back the caller's accounts (`vm.rs:509`). The
   transaction fails and nothing it did is kept.
3. In the model the run waits after the request forever: no reply, no finish, so no `ensures` applies. Every
   `always` clause has to hold of the trace that ends with the request, as it does of Agave's.
4. The model also has a run that Agave never has: the reply `-1` with nothing filled. The library answers
   with `exit(1)`, a trace with no finish. Agave's `abort` also fails the instruction, so the model has no
   success that Agave lacks.

## 5. Where the model is looser or stricter than Agave

These lists cover what reading Agave's path for these calls found: `cpi.rs`, `invoke_context.rs`,
`transaction.rs`, `serialization.rs`, `vm.rs` and the return-data and log calls. Nobody can show them
complete by reading. The conformance vectors (RQ-VER-023) find the rest, and each one found is a
nonconformance.

Looser means the model allows what Agave never does. That keeps every `always` and `ensures` claim true
of Agave, and it is listed so that no reader takes a claim to say more.

| Looser | Agave v4.5.0 |
|---|---|
| `invoke` may reply `-1` with nothing filled | Never returns an error to the caller: `cpi.rs:1044-1045`, `vm.rs:478-482` |
| A writable account's owner, lamports, size and data may change in any way within its room | The callee's runtime refuses changes it has no right to (`transaction-context/src/instruction_accounts.rs:91-128`, `:345-364`) and any change of the lamports' sum (`transaction.rs:625-650`); growth per transaction is bounded too (`transaction_accounts.rs:356-362`) |
| A named account's spare room may take any bytes | Agave zeroes bytes that went out of use (`cpi.rs:1294-1311`, `:1426-1431`), or maps the callee's buffer in (`cpi.rs:1069-1090`), and leaves the rest |
| An executable account that a meta makes writable may change | Skipped: `cpi.rs:1202-1209` |
| An invoke may succeed after the caller changed its accounts in ways Agave refuses as the call starts: lamports out of balance, or a change to an account it may not change | `transaction.rs:550-551`; `update_callee_account`, `cpi.rs:1286-1336`, through `instruction_accounts.rs:91-128` |
| An invoke may succeed when Agave always refuses it: reentrancy, depth, trace length, privilege escalation, unknown or refused programs, bad seeds, growth past the room, a callee that fails, compute units | `invoke_context.rs:251-269`, `transaction.rs:602-604`, `:562-582`, `invoke_context.rs:363-392`, `cpi.rs:238-261`, `:770-771`, `:1409-1416`, `:1044-1045`, `:994` |
| An invoke whose two input operands differ may succeed, writing into the second | The routine aborts (section 6) |
| `finish` always answers 0 | After a success Agave reads the input back and may still fail the instruction (`vm.rs:509`, `serialization.rs:633-719`) |
| `log` answers 0 for bytes that aren't UTF-8 | Fails the instruction: `syscalls/src/lib.rs:568-571` |
| `get_return_data` may answer 0 with nothing filled when the trace fixes return data that isn't empty, and any bytes and id once an invoke has replied | Answers the return data that is there: `syscalls/src/lib.rs:2145-2189` |
| `get_return_data` may write any 32 bytes as the id | Writes the id of the program that set the data: `syscalls/src/lib.rs:2176-2184`, `transaction-context/src/transaction.rs:664-675` |
| The program may go on at any instruction | It stops when its compute units run out, and with `virtual_address_space_adjustments` when it reads or writes past an account's data (`vm.rs:395-476`), or writes data it may not change, which is mapped read-only (`serialization.rs:29-52`) |

Stricter means the model refuses what Agave allows. As far as reading has gone, none of these refuses a
reply that Agave gives; each limits what a proved program may ask or do. Section 3 lists the vectors that
must test that.

| Stricter | Agave v4.5.0 |
|---|---|
| An invoke with bad metas, more than 10,240 bytes of instruction data or bad seeds is undefined | Fails the call: `cpi.rs:208-222`, `:843-847`, `:749-771` |
| An invoke with a position past the layout, or two sizes of the input, is undefined | Never sees either: the routine maps positions and passes one input |
| An invoke whose named entries show one key twice is undefined | May fail its pointer checks (`cpi.rs:488-514`), or take the first account info with that key and succeed (`cpi.rs:1209-1210`); a key read anew finds that account (`invoke_context.rs:413-424`) |
| A pointer kept in the input loses its provenance at each invoke reply, so the program can't use it after the call | Keeps the bytes as they were. The machine fills a buffer with plain numbers (Rattle `logic/semantics/machine/src/World.antt:204`) |
| More than 1,024 bytes of return data is undefined | Fails the instruction: `syscalls/src/lib.rs:2122-2123` |
| Accounts are named by position, the whole input is passed, and the routine builds the account infos | A program may hand Agave its own account infos (`cpi.rs:361-564`), with a data size that differs from the input's |
| A success ends with one `finish` over the whole input, and `main` returns a `u8` | Any 64-bit status other than 0 is an error code (`vm.rs:391-394`), so custom errors above 255 can't be returned |

## 6. What other parts must do

- **The loader (ADR-0001)** gives the layout as a read-only static: for each position, the offset of its
  entry, shared by repeats, and its data's size when the instruction began. The input stays one writable
  static.
- **The runtime routine (seam S4)**, for `invoke`, has to give Agave exactly what the row describes:
  - abort unless both input operands are the input region's start with its whole size, and the layout
    operand is the layout static with its size. The program's position is inside the layout, since the
    call is undefined otherwise (`invoke_footprint`'s test), so the routine reads only the layout's own bytes;
  - make the program id the key slot of the program's position, and one `SolAccountMeta` per meta, in the
    order sent, whose key is the slot of the meta's position and whose flags are the meta's bytes;
  - pass the instruction data as sent, and the seeds decoded exactly from the flat buffer, in order;
  - make one `SolAccountInfo` per distinct named entry, with the key, owner, lamports and data addresses of
    the entry from the layout, and the data size read from the entry's size field at the call;
  - keep all of these, aligned as Agave reads them, where no MIR object is, such as its own frame. Agave
    writes each changed data size back into the `SolAccountInfo` (`cpi.rs:1447`, through `:533-543`), so they
    can't share memory with anything MIR sees; the heap may hold MIR objects, so being below the input
    region (`cpi.rs:1115-1120`) is not enough;
  - write nothing else, and answer 0 once `sol_invoke_signed_c` returns.
  Open for S4: at the limits, 255 account infos of 56 bytes (`cpi.rs:94-104`) take 14,280 bytes, 255 metas
  of 16 bytes (`cpi.rs:85-89`) 4,080, and the seeds' slices of 16 bytes, 16 for the signers and 256 for their
  seeds, 4,352: 22,752 bytes with the 40-byte `SolInstruction`. A frame of the program's own calls is 4,096
  bytes by default (`solana-sbpf` 0.27.0 `src/vm.rs:52`, `:157`). Either the routine gets room that no MIR
  object uses, or `invoke` takes fewer accounts or seeds, a limit that `accepts_invoke` would then state.
- **The backend (ADR-0004)** compiles `finish` to "answer 0" only when its buffer is the whole input, and
  only where nothing writes the input between its reply and `main`'s return; the trace can't show such a
  write, so the backend's theorem or a check has to. `exit(n)` with `n` not 0 becomes `abort`.
- **The library** takes the whole context by `&mut` for `invoke` and passes it twice, turns `-1` into
  `exit(1)`, checks the callee's key in the input before it calls, and never writes a key.
- **The trace format (seam S5)** shows what an invoke changed rather than the whole input twice.
- **The link** needs Solana's signatures where Rattle's generated linking imports Linux's
  (`logic/generated/src/Linking.antt:33`, `:144-151`), and `report` and `exit` rows in `solana_calls`.
