# ADR-0014 details: what each option touches, and the runs that show it

Worked material for [ADR-0014](0014-invoke-fills-only-statics-of-accounts-passed-writable.md). Rattle is at
`3237c1496bb7566637d2bacf51c67d8c984d4e56`, and its paths below start at its `rattle/` folder: `logic/…`, `bazel/…`,
`compiler/…`. Agave is at `v4.5.0`, `889c59a6add6f8f9ee10aa604d8efd93cd788353`. The measurement patches and model
variants below were made outside every repository; nothing here is committed but this record.

## 1. How it was measured

Each run is `heavy timeout 600` on linux/arm64 with the toolchain's AnTT build 5, in four rounds of one job each.

- **The model.** Copies of `spec/solana` outside the repository, each with one change, checked by
  `toolchain/check-cases <copy>` on the pinned checkout: (i) `static_of` gives `writable = true`, and the admission
  proof allocates the same block, (a2); (ii) a static with no bytes gets the pointer 0 in the layout's list; (iii) a
  data static is writable to Rattle exactly when its place is writable, and the layout ends with a list of those statics
  and every buffer static, (a2n).
- **Rattle.** A measurement patch is put beside `0001` in `toolchain/patches/`, `toolchain/copy-rattle` makes a copy
  from both, its pin is written into `toolchain/copy.sha256`, and
  `RATTLE_COPY=<copy> toolchain/run-antt <folder> antt check --no-cache src` checks a library at its place in the copy,
  or a project outside the repository. The patch and the pin are put back afterwards.

| Run | Copy | What | Admitted | Not | Peak memory |
|---|---|---|---|---|---|
| (a2) model | checkout | `spec/solana`, its tests, 5 cases | 182, 253 | 0, 0; 5 cases ok | 251 MiB |
| Empty static's pointer 0 | checkout | the same | 182, 253 | 0, 0; 5 cases ok | 256 MiB |
| (a2n) model | checkout | the same | 184, 253 | 0, 0; 5 cases ok | 256 MiB at most |
| Baseline | pinned copy | `logic/semantics/machine`; `logic/sep`; `logic/reordering` | 177; 3,783; 296 | 0 | 343 MiB at most |
| (b1) shape | 0001 + `0002-updates-list` | `logic/specs`; `logic/sep`; `logic/linux/host`; `logic/generated` | 550; 3,783; 224; 910 | 0 | 465 MiB at most |
| (b1) row and fit | the same | the model with `invoke` rewritten; its fit | 181; 8 | 0; 0 | 206 MiB |
| (b1) with PF3 | 0001 + PF3 | the fit | 6 | 2: `fills_the_statics`, so `invoke_fits` | 231 MiB |
| (a1) fill | 0001 + `0002-fills-read-only` | `logic/semantics/machine`; `logic/sep`; `logic/reordering` | 170; 3,668; 285 | 9; 115; 11 | 374 MiB at most |

Each AnTT check took 0.4 to 1.6 s of wall time in its container, and each call of `run-antt` on a copy 8 to 15 s in
all, most of it the copy's tree hash; each copy took 31 to 37 s to make. Manifests: `0002-updates-list.patch` SHA-256
`b6ecd7b649e7921aaa770cf77a1fb5279c4f2e5f80606cc64a1e77d6b42c7db1`, after-generate
`2ca8d6f1be6b4132bed8e541bdb17a7d8f41decf27f888aaff9d17977a9dd833`; with PF3, after-generate
`028710e535b9dbeb3bd77c64cc1a91b588080f6c83ddf4596f99339355547b8c`; `0002-fills-read-only.patch` SHA-256
`b4bea7fb3b5ac1c3ee13b0ebc1d96bd920ed72cd7a5e904619d5ac493b89d31d`, after-generate
`eb9909a04a16272a030f3a61f5eb0f70c1a8bb706465c5bb55a659c190f315f5`.

## 2. (a1) A reply that fills a read-only block

The measurement patch, 22 lines added and 4 removed in `logic/semantics/machine/src/World.antt`, has `fill_buffers`
make the block writable for its store and then put the block's flag back (`with_writable`, `writable_at`).

Refused, each by `TypeMismatch` where its proof follows `fill_buffers`'s old steps:
`logic/semantics/machine/src/Proofs/Messages.antt`, `filling_keeps`; `Proofs/Progress.antt`, `filling_goes`;
`logic/sep/src/State/Threads.antt`, `filling_leaves`; `logic/sep/src/State/Buffers.antt`, `fills`;
`logic/sep/src/Proofs/OrdinarySteps.antt`, `filling_goes`; `logic/reordering/src/Proofs/Retraced.antt`, `filling`.
Left unchecked through them, among others: the machine's `progress`; `sep`'s `Adequate/` steps (`take_step`,
`still_safe`, `always_safe`, `call_returns`), `Proofs/Adequacy.antt` (`safe_with`, `is_safe`, `total_call_returns`) and
its call rules (`by_any_call`, `by_updating`, `by_call`, `exit_rule`, `report_rule`, `by_receiving`); `reordering`'s
`always_with_early_closes` and `ensures_with_early_closes`. `logic/sep/src/Adequate/` and `Proofs/Adequacy.antt` hold
6,702 lines.

Repairing them gives a crate nothing yet. A call's filled buffers enter the logic as `incoming`, a whole share of each
(`logic/sep/src/State/Buffers.antt`, lines 156 to 158); the heap's invariant says that a whole share is of a writable
block (`logic/sep/src/State/Accessing.antt`, line 110); and a read-only static is described only as readable,
`freadable`, a fractured share (`logic/ownership/src/Builtin.antt`, lines 37 and 38), as Linux's inputs are
(`logic/descriptions/src/Io/Inputs.antt`, lines 98 to 103), whose bytes stay as they are while shared. A sound patch
needs a share that the program may read and only a reply may change, its rules, and the adequacy proved again.
No other step of Rattle's semantics changes a block's bytes: mapping and remapping make new blocks
(`logic/semantics/machine/src/World.antt`, lines 233 to 241), and thread locals are copies
(`logic/semantics/memory/src/ThreadLocals.antt`).

## 3. (b1) A signature that sends and fills a list, and `invoke`'s fit to it

The measurement patch, 44 lines added and 4 removed. In `logic/specs/src/SystemCalls.antt`:

```antt
  updates_list : List Parameter → (may_pass : (argument : ℕ → ℕ) → Bool) (limit : Option ℕ) → CallSignature

parameters_of (updates_list parameters _ _) = parameters
passes (updates_list _ _ _) _ = false  -- `LoadsList` gives its footprint instead

abbrev pub list_tail : Target → (start : Pointer) (count : ℕ) → List Value
list_tail target start count = [ ptr start, size_operand target count ]

abbrev pub with_list : Footprint → List Buffer → Footprint
with_list it buffers = record it {
  arguments = it.arguments ++ (length buffers ∷ map (λ (b : Buffer). b.size) buffers);
  sent = it.sent ++ buffers;
  filled = it.filled ++ buffers;
}

LoadsList target row (updates_list parameters may_pass _) =
    (arguments : List Argument) (start : Pointer) (buffers : List Buffer)
    → map parameter_of arguments ≡ parameters
    → MayLend arguments
    → may_pass (λ index. get_or (footprint_of arguments).arguments index 0) ≡ true
    → let operands = operands_of target arguments ++ list_tail target start (length buffers) in
      let list = list_at target start (length buffers) in
      ((row.header operands).size ≡ 0)
      × ((header : Bytes)
          → (row.list header operands ≡ list)
            × ((bytes : Bytes)
                → IsList target buffers bytes
                → length buffers ≤ 1024
                → AreApart list buffers
                → row.footprint header bytes operands ≡ some (with_list (footprint_of arguments) buffers)))

IsAnswer (updates_list parameters _ none) call (pos count) = FitsBuffers call count parameters
IsAnswer (updates_list parameters _ (some limit)) call (pos count) =
    count < limit × FitsBuffers call count parameters
IsAnswer (updates_list _ _ _) _ (negsuc error) = error < 4095
is_an_exit (updates_list _ _ _) = false
```

And one clause each: `logic/sep/src/Operations/SystemCalls.antt`, `loads_nothing _ _ (updates_list parameters _ _) it
passed _ = absurd (false≢true (sym (and-false (keeps_apart parameters it.filled)) ∙ passed))`, since with parameters
not empty `is_defined` reduces to `false` only through `and-false`; and `logic/linux/host/src/Proofs.antt`,
`with_test (updates_list parameters _ limit) test = updates_list parameters test limit`. No other library of the stated
logic matches on `CallSignature` without a default clause. The compiler names no kind of signature, but it is rebuilt:
it refuses logic whose bytes differ from those it was built with (`compiler/proving/known-logic/src/lib.rt`, lines 52
to 76), and those hashes come from `stated_logic` (`bazel/BUILD.bazel`, lines 58 to 92), which holds `logic/specs` and
`logic/sep`. `logic/linux/host` is not in it.

**`invoke`'s row, rewritten.** Its operands become the callee's place, a pointer and a size for each of the metas,
instruction data, seeds and layout, then the list's start and length. It loads no header; its list is `list_at solana
start count`; its footprint sends the four buffers and each static of the list, fills each static of the list, and
shows `length statics` and each size after the four sizes, as `with_list` does. A place past the layout is the
runtime routine's to refuse, as a list that is not the layout's is. In `src/Invoke.antt`, 32 lines out and 24 in;
`layout_counts` and `statics_list` go. Three facts of `tests/src/Invoking.antt` change with the operands.

**The fit, checked on the patched copy** (86 lines): `invoke_fits : HasCallAs (is_report "invoke") solana solana_calls
"invoke" (updates_list [ starts_as accepts_invoke, takes_u32, sends_bytes, sends_bytes, sends_bytes, sends_bytes ]
(λ _. true) (some 1))`. Its parts: the row loads the list that the last two operands give (`lists_the_statics`); the
footprint is `with_list` of the arguments' footprint, through `reads_the_list` as `finish`'s fit does
(`fills_the_statics`); the request's test is the row's `accepts_invoke`; and every allowed reply, 0 or the one error,
is an answer below 1 that counts no byte (`invoke_answers`). With PF3, `filled = it.filled` in `with_list`, AnTT
refuses it: "TypeMismatch: in `fills_the_statics`: … differ only where one has `statics` (expected) and the other has
`[]` (found)", and `invoke_fits` with it.

**The request's test on the crate's side.** The library of signatures cannot read `spec/solana`, so the signature's
`starts_as` must restate `accepts_invoke` and what it reads, about 120 lines, kept equal to the row's by the fit.
Otherwise the row accepts every request and its `allows` takes the tests: a request with bad flags, past a limit or
with one key shown twice then gets any reply, which no claim can rely on.

**The bound.** `cut_buffer` cuts a buffer piece into at most four statics, the account pointers only in the last
piece; there are n + 1 buffer pieces and n data pieces for n accounts, so the input has at most 3(n + 1) + 1 + n =
4n + 4 statics, 1,024 at 255 accounts (`spec/solana/src/Loader.antt`, `cut_buffer`, `parts_from`). The loader's fact at
255 accounts of 1 byte gives 767 (`spec/solana/tests/src/Statics.antt`). `may_give` bounds the places, so the accounts,
by 255. The list that (a2n) gives `invoke` is a part of it.

## 4. The model's side

**(a2n), as measured.** `src/Serialization.antt`: a piece says whether a call may fill it, `is_fillable`, true for a
buffer piece and the place's `is_writable` for a data piece. `src/Loader.antt`: a part copies it; `static_of` gives
`writable = one.is_fillable`; `layout_words` ends with the count of the fillable statics and each one's start and size.
The admission proof allocates the same block, and the fact on the layout's length at 255 accounts becomes 4,346 words.
32 lines added and 9 removed in four files. `Part.is_writable` stays Agave's, and `regions` reads it, so the vectors
still judge each region's writability (RQ-PLAT-023). `invoke` reads the fillable list; `finish` keeps the whole one.

**Why data passed read-only never changes.** Agave writes back an account, and refreshes its region, only if it is
writable in the callee's instruction (`program-runtime/src/cpi.rs`, lines 1038, 1039, 1057 and 1250), and an account
read-only in the caller cannot be (`program-runtime/src/invoke_context.rs`, lines 363 to 367); the program cannot store
into it either, since it is read-only to the program in both Agave and the model.

**What a guarantee says on Solana.** Rattle's `IsCorrect` (`logic/guarantees/src/Guarantee.antt`, lines 116 to 133):
- `always`, `ensures` (through `ends_well` for a run that returns or exits) and `keeps_limit` hold of every Agave run:
  Agave's trace is a prefix of a model run's, and a run that faults has no `ensures` to meet.
- `ends_well` also says that no run faults (`MayEndAs _ faulted _ = ⊥`, line 72;
  `logic/semantics/machine/src/Machine.antt`, line 43), and with `terminates` a total program ends well. Under (a2)
  neither reaches Agave for a store into any account data the program cannot change; under (a2n), only for data of an
  account passed writable that the program cannot change, as `can_data_be_changed` decides
  (`program-runtime/src/serialization.rs`, lines 59 and 60).

**The control that replaces it.** Proposed requirement, `RQ-LIB`: "`library/svm`'s safe interface shall store into an
account's data only when the program can change it: the account passed writable and owned by the program." Added to
HZ-2's control in `HAZARDS.md`: "The model lets a store into data of an account passed writable that the program cannot
change succeed, where Agave fails the instruction (ADR-0014). The library's safe interface never makes one (RQ-LIB),
and no claim says that a proved program never faults." `CLAIMS.md`: the row "Rattle proves much of the routine memory
safety itself" gains that a store into account data the program cannot change is the library's to prevent, not the
proof's; and no claim may say that a proved program never fails or faults on Solana. RQ-PLAT-004 becomes read-only
"wherever a validator maps them read-only and the instruction passes them read-only"; RQ-PLAT-009 says that the event
omits data passed read-only, which the input gives.

**An empty static's pointer.** `static_list` gives a static with no bytes the pointer 0, so that the layout's lists meet
`IsList`'s `0 < size ⊎ address ≡ 0` (`logic/specs/src/SystemCalls.antt`, lines 334 to 341). Sending or filling 0 bytes
at 0 checks only the alignment, 1 (`logic/semantics/memory/src/Memory.antt`, lines 106 to 111 and 122 to 124). The
places' data pointers keep pointing to the static. Measured: every fact and case still checks.

**One definition of the layout.** Today `Loader.antt`'s `layout_words` writes the words and `Invoke.antt`'s `word_at`
and `place_of` read them at offsets of their own. Proposed: the loader's `spec/solana/src/Layout.antt` holds the counts'
words, a static's two words, a place's seven fields in order and the fillable list, with the word index of each;
`layout_words` writes through it and the rows read through it. A fact on the loader's hand-built inputs then shows that
the rows' reading of the layout, each static placed where `placed_at` says, is `account_addresses`.

## 5. What seam S3 must hold before the library relies on it

`docs/seams/events-and-calls.md`, frozen once written and changed only by an ADR:

- For each call: its name as MIR writes it; its operands in order, with their types; what it loads first; what each
  buffer of the request and of the reply is, in order; the arguments the request shows; and the results and replies
  that the row allows, with the error that fills nothing.
- The layout's format, by reference to `Layout.antt`, and what the runtime routine refuses: a list or layout that is not
  the loader's.
- Which statics a program may write: those of accounts it can change, by `can_data_be_changed`
  (`program-runtime/src/serialization.rs`, lines 59 and 60), a duty that the model leaves to the library.
- The signature of each call, and the kind of share a crate must hold of each buffer.
- How a claim reads the events: the program called, return data as the trace fixes it, `EndsByFinish`, and data passed
  read-only from the input.
- Which Agave system call each row stands for, or that it compiles to none, with sources.
- One worked request and reply for each call, in bytes, as `spec/solana/tests/src/Requests.antt` builds them.

## 6. What this does not show

- No crate calls `invoke` on a patched copy: the `Callable` lemma is not written, and its cost is estimated from
  `logic/sep/src/Operations/BufferLists.antt` (306 lines).
- The libraries checked are those that match on `CallSignature` or unfold `fill_buffers`; Rattle's tests and the
  libraries above them were not checked on any patched copy. No compiler was built from one.
- The bound of 4n + 4 is read from the code, not proved; the measured count at 255 accounts is 767.
- (a2n)'s fillable list is measured in the loader only; no row read it.
