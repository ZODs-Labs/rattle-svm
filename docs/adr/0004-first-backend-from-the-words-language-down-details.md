# ADR-0004 details: what Rattle's bootstrap backend owes to x86, and what sBPF v3 lacks

Worked material for [ADR-0004](0004-first-backend-from-the-words-language-down.md). Sources:
- Rattle at `3237c1496bb7566637d2bacf51c67d8c984d4e56`. Commands run in its `rattle/` folder, or in
  `rattle/bootstrap/backend/src` (the backend) or `rattle/bootstrap/proof/src` (its proof) where they say so.
- `anza-xyz/agave` at `v4.5.0` (`889c59a6add6f8f9ee10aa604d8efd93cd788353`), its latest release, written `agave:`.
  It runs programs up to V3 (`syscalls/src/lib.rs`, `max_sbpf_version`) and pins `solana-sbpf` `=0.27.0` (`Cargo.toml`).
- `anza-xyz/sbpf` at that `v0.27.0` (`da5dbc0f016706258c47099faabb92dd10b89c85`), written `sbpf:`. Its latest
  release, `v0.32.0` (`d4c63c045e87c6dd0cbd9de31d2bb1689f687a18`), has the same switches for V3 in `src/program.rs`.

## Counts
| Number | Where, command, and what it printed |
|---|---|
| Backend: 37 files, 4,684 lines | backend: `find . -name '*.antt' \| wc -l` (37); `cat $(find . -name '*.antt') \| wc -l` (4684) |
| 17 files match `Rattle\.assembler\|X64\|x64` | backend: `grep -rlE 'Rattle\.assembler\|X64\|x64' . \| wc -l` (17) |
| 14 import the x86 assembler, 4 of them only for operand widths, so 10 emit x86 (1,671 lines) | backend: `grep -rlE '^from Rattle\.assembler' . \| wc -l` (14); `grep -hE '^from Rattle\.assembler' Arithmetic.antt Objects.antt Operands.antt Words.antt` prints only `Bits8` to `Bits64` and `Width`; `wc -l` of the ten files below (1671 total) |
| 10 more name x86's frame or target, or Linux, without emitting x86 (1,158 lines) | backend: `wc -l Frames.antt Index.antt Linker.antt Linker/*.antt Program.antt Source.antt Survey.antt` (1158 total) |
| Proof: 156 files, 40,446 lines, 112 matching the pattern | proof: the same three commands (156, 40446, 112) |
| Every class | the classifier below |
| 20 importable proof files (7,056 lines) need `target ≡ x86_64` | proof: the second script below |
| Floats: 1,138 lines, 976 of them `instr` | proof: `wc -l Control/Floats.antt Control/Floats/*.antt` (1138 total; `RoundTrip.antt`'s 162 are `none`) |
| The program-level proofs, 142,416 lines | `rattle/`: `cat $(find DIR -name '*.antt') \| wc -l` for each folder in their table; for all five, `cat $(find compiler/backend/refinement/linux compiler/backend/refinement/threads compiler/backend/runtime/theory compiler/backend/refinement/x86 compiler/backend/refinement/model -name '*.antt') \| wc -l` (142416) |
| x86's instruction types, 218 lines, and their meaning, 442 | `compiler/backend/`: `wc -l x86/assembler/src/instruction.rt x86/assembler/specs/Machine.antt` (218, 442) |
| What importable files take from mounted crates: 73 imports, 57 names, from 1,695 lines | the third script below; `compiler/backend/`: `wc -l x86/assembler/specs/Machine.antt x86/assembler/specs/Loaded.antt x86/assembler/specs/Instructions.antt x86/assembler/lemmas/Bytes.antt codegen/baseline/refinement/specs/Convention.antt codegen/baseline/refinement/lemmas/Values.antt codegen/baseline/refinement/specs/Internal/Value/Typing.antt object/specs/Data.antt object/specs/Types/Contents.antt` (1695 total) |

The classifier joins each import, `pub` re-exports included, with its indented lines, and prints the strongest class
a file has: `linux` (Linux, its runtime, the ELF linker, the Linux program), `instr` (x86 instructions, the
backend's x86 code, x86's frame layout), `core` (the x86 machine's state: `Core`, `Linked`, `Goal` and the like),
`pure` (only helpers for arithmetic, bytes and values that live in x86 modules, such as `wrap`, `stored`, `Holds`,
`padded`), `none`, or `list` (a file of `pub mod` lines). Importing only widths, or only `Home` and `Plan` from
`Frames`, counts for nothing. A whole-module import (`use M`, at most three fields) of a state module counts as
`core`, since it names everything in it. `Frames.antt` itself is `instr`: its constants are x86's frame.

```sh
for f in $(find . -name '*.antt' | sort); do awk -v f="${f#./}" '
  function end() { if (s != "") { n = split(s, w, /[ ,]+/); m = w[2]; k = ""
      if (m ~ L) k = "linux"; else if (m ~ I) k = "instr"; else if (m ~ S) k = "pure"
      else if (m ~ /^RattleMini[.]Frames$/) for (j = 4; j <= n; j++) { if (w[j] ~ F) k = "instr" }
      if (k != "") { widths = n > 3
        for (j = 4; j <= n; j++) { if (w[j] !~ W) widths = 0; if (k == "pure" && w[j] ~ C) k = "core" }
        if (n <= 3 && k == "pure") k = "core"
        if (!widths || k != "pure" && k != "instr") c[k] = 1 } }
    s = "" }
  BEGIN { L = "^(Rattle[.](linux|runtime|runtime_theory|link)|RattleLinux|RattleLinuxInputs|RattleListing|RattleMini[.](Linker|Program|Source|Survey|Index))([.]|$)"
    I = "^(Rattle[.]assembler[.]specs[.](Instructions|Encoding|Assembler|Labels|Follows|Lemmas[.](Appends|Symbols|Lengths))|Rattle[.]x64_refinement[.]specs[.]Instructions|Rattle[.]assembler_theory|Rattle[.]x86_processor|X86|X86User|RattleMini[.](X64|Code|Commands|Streams|Runtime|Control|Statements[.](Calls|Atomics|Floats)))([.]|$)"
    S = "^(Rattle[.]assembler[.]specs[.](Machine|Loaded|Running|Lemmas[.](Running|Bytes))|Rattle[.]x64_refinement)([.]|$)"
    F = "^(image_depth|result_depth|spare_depth|first_home|temporary_bytes)$"
    W = "^(Width|Bits(8|16|32|64)|byte_count|as)$"
    C = "^(Core|Linked|Goal|From|World|Runner|the_processor|state_of|assume_(valid|words)|take_step|forget_step|same_core|has_faulted|use_memory|same_address|AreWords|IsUserAddress|set_register|on_x86)$" }
  /^(pub )?(from|use) / { end(); s = $0; sub(/^pub /, "", s); next }
  /^    / && s != "" { s = s " " $0; next }
  { end() }
  /^pub mod / { mods++ } /^(abbrev|unfoldable|pub|data|record|mod|mutual|infix)/ && !/^pub mod / { defs++ }
  END { end(); k = "none"; split("pure core instr linux", o, " "); for (i = 1; i <= 4; i++) if (o[i] in c) k = o[i]
    if (f ~ /^Frames[.]antt$/) k = "instr"
    if (mods && !defs && k == "none") k = "list"
    printf "%s %d %s\n", k, NR, f }' "$f"; done | awk '{ c[$1]++; l[$1] += $2 } END { for (k in c) print k, c[k], l[k] }'
```

Backend: `none 15 1819`, `list 2 36`, `instr 9 1538`, `linux 11 1291` (`instr` is the 8 emitters and `Frames.antt`;
`linux` holds `Runtime.antt` and `Runtime/Drafts.antt`, which also emit x86, and `Index.antt`, which fixes the
target to `x86_64`). Proof: `none 18 3380`, `pure 28 9149`, `core 18 6248`, `instr 57 16499`, `linux 24 5014`,
`list 11 156`. Without the last `awk` it prints each file; grouping the `instr` files by folder gives `Machine 19 5313`,
`Control 33 9601` and 5 files more. The non-float `core`, `instr` and `linux` files are 95 with 26,785 lines, 8,669
of them in `Control/`: `awk '$1 ~ /^(core|instr|linux)$/ && $3 !~ /Floats/ { l += $2; if ($3 ~ /^Control\//) c += $2 }
END { print l, c }'` on that output prints `26785 8669`. Importable means `none` and `pure` less floats: 45 files,
12,367 lines (12,523 with lists).

Of those, 20 files with 7,056 lines state their lemmas for `declarations.target ≡ x86_64`, or import one that does,
through `RattleMiniProof`. They reach `x86_64` through four things: `scalar_layout` and the other layouts
(`Encodings/Arrangement.antt`, line 122), `max_type_size` (`Encodings/Choosing.antt`, `Objects/Layouts.antt`),
`little_endian` (`Encodings/Checks.antt`, `Encodings/Leaves.antt`, `Data/Constants.antt`) and `has_intrinsic`
(`Simple/Computed.antt`, line 686); the rest only pass on `is_for_x86` (`Encodings/Laws.antt`, line 72) or import a
file that names it. `Objects/Scalars.antt`, which uses `on_x86` (lines 278, 455), is `core`, so it isn't counted
among the importable, but it is tied, and it ties `Simple/Signs.antt`. The other 25 files, with 5,311 lines, aren't
tied. With a scratch folder `$out` outside the checkout:

```sh
grep -rlE 'x86_64|is_for_x86|on_x86' . | sed 's,^[.]/,,' > "$out/tied"
for f in $(find . -name '*.antt'); do grep -oE '^(pub )?(from|use) RattleMiniProof[.][A-Za-z0-9_.]+' "$f" |
  sed -E "s,.*RattleMiniProof[.],,; s,[.],/,g; s,^,${f#./} ,; s,$,.antt,"; done > "$out/edges"
awk 'NR == FNR { t[$1]; next } { from[++n] = $1; to[n] = $2 }
  END { do { more = 0; for (i = 1; i <= n; i++) if ((to[i] in t) && !(from[i] in t)) { t[from[i]]; more = 1 } } while (more)
    for (f in t) print f }' "$out/tied" "$out/edges" > "$out/closure"
awk 'NR == FNR { t[$1]; next } ($1 == "none" || $1 == "pure") && $3 !~ /Floats/ { if ($3 in t) { a++; x += $2 }
  else { b++; y += $2 } } END { print "tied", a, x, "free", b, y }' "$out/closure" "$out/classes"
```

Here `$out/classes` is the classifier's per-file output. It prints `tied 20 7056 free 25 5311`. The free files are
the arithmetic (`Arithmetic.antt` and `Arithmetic/`, 3,476 lines), `Machine/Meaning.antt`, `Machine/Words.antt`,
`Machine/Scene.antt`, `Machine/Commands/Written.antt`, and small files about digits, shapes, levels and orderings.

The classifier reads each file's own imports, not those of the files it imports. Four importable files, 1,766 lines
(`awk 'NR == FNR { k[$3] = $1; n[$3] = $2; next } k[$1] ~ /^(none|pure)$/ && $1 !~ /Floats/ && k[$2] ~ /^(core|linux)$/
{ f[$1] = n[$1] } END { for (x in f) { c++; l += f[x] } print c, l }' "$out/classes" "$out/edges"` prints `4 1766`),
import files that we restate or redo: `Simple/Signs.antt`, `Operands/Constants.antt` and `Simple/Computed.antt`
import `Objects/Scalars.antt` or `Operands/Reading.antt`, and `Data/Constants.antt` imports `Data/Chunks.antt`. The
counts stand: imported unchanged, they bring Rattle's versions of those files in as checked dependencies beside our
own, and we write none of their lines. All four are among the 7,056 tied lines, and `Data/Chunks.antt` brings the
runtime's theory into the mounts.

What the importable files take from Rattle's mounted crates, which only `bootstrap/mounts/generate.sh` writes into
`build/mounts`:

```sh
awk 'function end() { if (s != "") { n = split(s, w, /[ ,]+/); if (w[2] ~ /^Rattle[.][a-z_0-9]+[.]/) { st++
      for (j = 4; j <= n; j++) if (w[j] != "" && w[j] != "as") names[w[2] " " w[j]] } } s = "" }
  /^(pub )?(from|use) / { end(); s = $0; sub(/^pub /, "", s); next }
  /^    / && s != "" { s = s " " $0; next }
  { end() }
  END { end(); for (k in names) c++; print st, c }' FILES
```

On the 15 backend files classed `none` it prints `11 15` (from `Rattle.object`'s types and specs, and the assembler's
widths); on the 45 importable proof files, `62 42` (the assembler's `Machine`, `Loaded`, `Lemmas.Bytes` and widths;
`x64_refinement`'s `Convention`, `Lemmas.Values` and `Internal.Value.Typing`). Those names come from the 1,695 lines
counted above, and from the types that `generate.sh` makes from `object/src/symbol.rt`, `object/src/relocation.rt`
and `x86/assembler/src/instruction.rt`.

The ADR's sums: 2,829 = 1,671 + 1,158; 7,130 = 1,819 + 5,311; 12,529 = 3,380 + 9,149; 14,186 = 1,819 + 12,367;
20,537 = 16,499 − 976 + 5,014; 22,747 = 6,248 + 16,499; 26,785 = 6,248 + 20,537; 39,308 = 40,446 − 1,138;
73 = 11 + 62; 57 = 15 + 42.

## The ten files that emit x86
Line ranges are definitions only; `sed -n 'A,Bp' FILE | wc -l` gives each count.

| File | Lines | What is about x86 | What could move above the seam unchanged |
|---|---|---|---|
| `X64.antt` | 323 | All: words into `rax` to `r10`, temporaries in the 256 bytes below `rsp`, `cmp` and `set`, `mul` and `div` on `rdx:rax`, `lzcnt`, `tzcnt`, `popcnt`, 128-bit division a bit at a time with `adc` and `sbb`, a loop that compares bytes | Nothing. How it orders operands to need few registers is an idea, not code |
| `Control.antt` | 313 | The statement walk's jumps, counted in x86 bytes, and `jump_if_zero`; `LockedOp`; Linux's routines for intrinsics; the frame plan's padding from x86's convention (70, 71, 90) and its first home and six argument registers (124, 126) | 135–166 (32), the tests a `switch` makes, which give words; and 50–58, 74–80, 117–121 (21) of the frame plan: `round_up`, the groups, `storage_at`, `plan_with` |
| `Code.antt` | 309 | 111–309 (199): x86 encodings, their quick forms, and jumps of 5 and 6 bytes that count from their end | 22–109 (88): code as a tree of sized pieces, joining, `is_valid`, `given` |
| `Statements/Calls.antt` | 196 | `rdi` to `r9` and `r11` for arguments and the result's place, the prologue's check against `r15`, the image's address from `lea [rip]`, `call rax`, `jmp rax`, `leave` | 33–47, 54–56, 118–129, 145–175 (61): `Passed`, `lay` for constants passed by address, `receive` as commands |
| `Commands.antt` | 154 | Every command as x86: moves through `rdi`, `rsi`, `rdx`; fills by `imul` with `0x0101…` | 57–61 (5): `widest` |
| `Runtime.antt` | 132 | x86-64 Linux's start code, page mapping, threads, waits and wakes, vDSO calls, `ud2` | 96–123 (28): what a linker checks of the runtime's definitions |
| `Statements/Floats.antt` | 75 | SSE arithmetic and comparisons | Nothing needed: floats are refused |
| `Statements/Atomics.antt` | 65 | `lock` add, exchange and compare-exchange; a fence as a locked add | 24–25 (2): `atomic_width`. With one thread, plain loads and stores do |
| `Streams.antt` | 58 | Loops that copy and fill through `rdi`, `rsi`, `rdx` | 15–16 (2): `Way` |
| `Runtime/Drafts.antt` | 46 | An assembler for x86 listings | Nothing |

## Function addresses
Rattle's words give an item the address `frame.image + offset` (proof `Machine/Meaning.antt`, `address_for`), and
`Fits` asks every placed item for `offset < 2^31` (`Machine/Scene.antt`). A descriptor holds the address of its
function's code (backend `Data.antt`, `descriptor_datum`), and tables with methods point to descriptors. V3 puts
read-only data at 0 and code at 2^32 (sbpf: `src/ebpf.rs`, `MM_RODATA_START`, `MM_BYTECODE_START`; `src/elf.rs`,
`EXPECTED_PROGRAM_HEADERS`), and `callx` takes the absolute address (`src/interpreter.rs`, `CALL_REG`). So with real
addresses, no `Scene` exists for a program with a function pointer, a `dyn` call or a table with a method. The way
out: function items get places that aren't real, in a window after the read-only data, in the order and spacing of
the code, and a call through a pointer adds the constant `2^32 − start of the window` before `callx`: `lddw` and
`add64`, 3 slots per indirect call, or 1 with a register kept for it. `Fits` holds; our proofs of the link and of
calls carry the shift. A function pointer is the address just past its descriptor (backend `Item.antt`, line 15;
`Operands.antt`, `pointer_to`, `plus it 8`), in read-only data, and `code_behind` loads the descriptor's word. So a
pointer turned into an integer is a real read-only address; only the descriptor's word, which the program never sees
as a pointer, holds a window address.
`Fits` also bounds the frame pointer and every item's address by 2^47, x86-64's user space. V3's regions start at
multiples of 2^32, the last, the input, at 2^34 (sbpf: `src/ebpf.rs`), so the stack and the window lie far below it,
and `Machine/Scene.antt` can be imported as it is.

Address 0: the strict V3 ELF puts the read-only segment at `p_vaddr` 0 (sbpf: `src/elf.rs`, lines 534 to 566), so
the first item laid out there has address 0. References and function pointers are `non_null` with a null niche
(Rattle `logic/semantics/language/src/Syntax.antt`, line 44; `logic/semantics/language/tests/src/Layouts.antt`, lines
44 and 75), and `Fits` doesn't exclude offset 0. Placed first, `static A: u8 = 1;` would make `Some(&A)` read as
`None`. So the linker leaves address 0 to nothing that a reference or function pointer can name.

Formatting: Rattle's `core` has none, and its panics take a `&str` (`library/core/src/panicking.rt`). In `std`,
`format!`, `write!` and the panicking macros are built to call no `dyn` (`library/std/src/fmt/eager.rt`,
`fmt/pieces.rt`), but `fmt::Arguments` is a `&dyn` (`fmt.rt`, line 57) and `fmt::write` takes a `&mut dyn Write`
(`fmt/functions.rt`, line 11). A Solana port of formatted logs that keeps those two needs the shifted places.

## What sBPF v3 lacks that the backend assumes
| The backend assumes | sBPF v3 | Source |
|---|---|---|
| 16 registers, of which it uses 13 | 10 writable, `r0` to `r9`. `r10` is the frame pointer and can't be written | sbpf: `src/ebpf.rs` (`FRAME_PTR_REG`), `src/verifier.rs` (`check_registers`) |
| Six argument registers, `r11` for the result's place | No argument registers in the VM: a local callee sees `r0` to `r9` as its caller left them, and `exit` restores `r6` to `r9` and `r10`, so `r0` to `r5` can carry results. A system call takes `r1` to `r5` and gives `r0`. Otherwise `r1` to `r5` as arguments is only the Solana ABI's convention | sbpf: `src/interpreter.rs` (`push_frame`, `EXIT`), `src/vm.rs` (`invoke_function`), `doc/bytecode.md` (Registers) |
| Flags: `cmp` then `set`, `adc`, `sbb` | None. Only compare-and-branch, so a 0 or 1 takes a branch | sbpf: `src/interpreter.rs` (BPF_JMP64 class) |
| A product's high half, from `mul` | None. `uhmul64` and `shmul64` belong to the PQR class, which only V2 enables | sbpf: `src/program.rs` (`enable_pqr`), `src/interpreter.rs` (`UHMUL64_REG`) |
| 128-bit division by a loop with carries | Unsigned 64-bit `div` and `mod` only; signed division is V2 only. Division by a zero register aborts | sbpf: `src/interpreter.rs` (`DIV64_REG`, `SDIV64_REG`) |
| Bit counts: `lzcnt`, `tzcnt`, `popcnt` | None; the verifier refuses unknown opcodes | sbpf: `src/verifier.rs` (`UnknownOpCode`) |
| Nothing of 32-bit operations: words are 64 bits | `add32`, `sub32` and `mul32` sign-extend to 64 bits; the other 32-bit operations zero-extend. Subtract-immediate is `dst - imm`; only V2 swaps it | sbpf: `src/interpreter.rs` (`sign_extension`), `src/program.rs` (`explicit_sign_extension_of_results`, `swap_sub_reg_imm_operands`) |
| Indirect calls, `call rax` | `callx`, with the absolute target in `dst` in V3 | sbpf: `src/program.rs` (`callx_uses_dst_reg`), `src/interpreter.rs` (`CALL_REG`) |
| An indirect jump, `jmp rax` | None | sbpf: `src/verifier.rs` (the opcodes it accepts) |
| Jumps of 2^31 bytes; `movabs`; displacements of 2^31 | Jumps of 32,767 instructions and memory offsets of 32 KiB (`off` is 16 bits); `lddw` takes two slots, and a jump into its second is refused | sbpf: `src/ebpf.rs` (`get_insn`), `src/verifier.rs` (`check_load_dw`, `JumpToMiddleOfLDDW`) |
| Calls by address | A local `call` has `src = 1` and goes to `pc + imm + 1`; a system call is `call` with `src = 0` and the Murmur3-32 hash of its name | sbpf: `src/program.rs` (`calculate_call_imm_target_pc`), `src/interpreter.rs` (`CALL_IMM`), `src/ebpf.rs` (`hash_symbol_name`) |
| The image's address from `lea [rip]`; every item within 2^31 bytes of it; address 0 unused | Fixed regions: read-only data at 0, code at 2^32, stack at 2^33, heap at 3 · 2^32, input at 2^34. Address 0 is read-only data | sbpf: `src/ebpf.rs` (`MM_RODATA_START` and the rest), `src/program.rs` (`enable_lower_rodata_vaddr`) |
| Writable statics, zeroed data, thread locals | At most two segments: read-only at 0 and executable at 2^32. Nothing writable, nothing relocated | sbpf: `src/elf.rs` (`load_with_strict_parser`) |
| Atomics with `lock` | No atomic instruction, and one thread | sbpf: `src/verifier.rs` (the opcodes it accepts); anza-xyz/rust `solana-tools-v1.59`: `compiler/rustc_target/src/spec/base/sbf_base.rs` (`singlethread: true`) |
| A stack check in each prologue, against `r15` | No limit to check. The VM aborts at call depth 64 and outside the stack, but a frame that runs past its 4,096 bytes writes the next one without a fault | sbpf: `src/interpreter.rs` (`push_frame`); agave: `program-runtime/src/vm.rs` (`configure_program_regions`) |
| Frames of any size below 1 GiB | 4,096 bytes per call, below 64 calls, in one region of 256 KiB | below |

Frames are fixed. Each `call` adds `stack_frame_size` to `r10`, which Agave sets to 4,096 (sbpf: `src/vm.rs`,
`DEFAULT_STACK_FRAME_SIZE`; agave: `program-runtime/src/execution_budget.rs`). Moving `r10` by hand, `add64 r10, imm`,
is V1 and V2 only, and gaps between frames are V0 only (sbpf: `src/program.rs`, `manual_stack_frame_bump`,
`stack_frame_gaps`). The region is `stack_frame_size * max_call_depth`, 64 × 4,096 (sbpf: `src/vm.rs`, `stack_size`;
agave: `MAX_CALL_DEPTH`). A frame is not cleared on a call; Agave zeroes the stack between runs (agave:
`program-runtime/src/mem_pool.rs`, `reset`). Frames grow up: a callee's frame lies above its caller's, while
Rattle's statement of a function lets a callee overwrite the stack below `frame_top` (Rattle
`compiler/backend/refinement/function/src/Processor.antt`).

What that does to "every local in memory": in the VM's frames, a function's homes, storage, copies of constants
and outgoing arguments must fit in 4,096 bytes, at most 512 words, and the compiler must prove it, since nothing
faults when a frame runs into its neighbour. A function that doesn't fit overflows as it starts, which the theorem
allows, so it never runs. Dynamic frames would have let the prologue size each frame as x86 does. In V3 a stack of
our own does the same: a pointer in `r9`, which the VM saves at each call and restores at `exit`, grows down
through the whole 256 KiB and is checked at entry. The check is 4 slots, run once per call: `add64 r9, -size`;
`lddw r0, 2^33`, two slots, since the bottom doesn't fit a 32-bit immediate; `jlt r9, r0` to the abort. A second
kept register holding 2^33 makes it 2 slots. A frame over 32 KiB also needs address arithmetic, past `off`'s reach.

sbpf's `doc/bytecode.md` disagrees with its code on frames, `callx` and the bounds of jumps; the facts cite the code.

## The program-level proof
Rattle's `bootstrap/proof/src/Theorem.antt` ends in `IsCompiledFrom` and `executable_meets_claim` (Rattle's
`linux`), and `Theorem/Backed.antt` stands on `runtime_theory`, the threads and the x86 model's use. Solana needs a
counterpart of each, for one thread, no kernel and a few dozen system calls. The method, T0: drop the parts with no
Solana counterpart, tests included, then scale the rest by a ratio whose reason the table gives.

| Folder in `rattle/` | Lines | No Solana counterpart | Rest | Ratio, and why | Solana's estimate |
|---|---|---|---|---|---|
| `compiler/backend/refinement/linux` | 53,527, with 6,456 of tests | Signals 8,191, mapping 6,568, futexes 2,074, vDSO 1,502, atomics 660, tests 6,456 | 28,076 | 0.3 to 0.5: a few dozen calls, with no descriptors, files, processes or signals | 8,400 to 14,000 |
| `compiler/backend/refinement/threads` | 43,479, no tests | `Proofs/Sharing` 13,985 and `Proofs/Landing` 6,220, about store buffers | 23,274 | 0.25 to 0.5: one thread, no kernel's phases, runs that the compute budget ends | 5,800 to 11,600 |
| `compiler/backend/runtime/theory` | 17,290, no tests | `lemmas/Vdso` 1,615 and `lemmas/Memory` 4,139 | 11,536 | 0.1 to 0.25: entry, abort and stubs for system calls, not start code, threads and waits | 1,150 to 2,900 |
| `compiler/backend/refinement/x86` and `model` | 28,120, with 1,007 of tests in `x86/tests` | tests 1,007 | 27,113 | 0.1 to 0.3: fixed 8-byte instructions, about 100 opcodes, no flags, no store buffers | 2,700 to 8,100 |
| The x86 model, trusted (`x86-model/`, the files in `model.lock`) | 137,016 | — | 137,016 | 0.015 to 0.031: one step of sBPF touches 4,222 lines of sbpf's Rust outside tests (below), at 0.5 to 1.0 lines of AnTT per line of Rust, without the JIT, the debugger or the error plumbing | 2,100 to 4,200 of trusted `spec/machine` |

Tests: `find DIR -path '*/tests/*' -name '*.antt' | xargs cat | wc -l` prints 6456 for `linux`, 1007 for `x86`, and 0
for the others. Each part with no counterpart: `find compiler/backend/refinement/D -name '*.antt' | xargs cat | wc -l`
for `D` in `linux/lemmas/Follows/Signals` (8191), `.../Mapping` (6568), `.../Futex` (2074), `.../Vdso` (1502),
`linux/lemmas/Atomic` (660), `threads/src/Proofs/Sharing` (13985) and `.../Landing` (6220); in
`compiler/backend/runtime/theory`, `lemmas/Vdso` (1615) and `lemmas/Memory` (4139). What a step of sBPF touches,
outside tests: in sbpf's `src/`, `awk '/^#\[cfg\(test\)\]/ { exit } { n++ } END { print n }' F` for `interpreter.rs`
(642), `ebpf.rs` (701, decoding), `memory_region.rs` (1151, every load and store), `vm.rs` (589, frames and config),
`program.rs` (657, the version's switches) and `verifier.rs` (482): 4,222 in all. The x86 model's count: in the checkout's root, `cd x86-model && cat $(awk '{print $2}'
../rattle/compiler/backend/refinement/model/source/model.lock) | wc -l` (137016). In all, 18,000 to 37,000 lines of
proof and 2,100 to 4,200 of trusted spec, T0, the same for every option.

## Constraints on other parts
The Solana target, which the lane for `spec/solana` defines. A bridge that carries the tied lemmas to it needs it to
take `x86_64`'s layout fields: 64-bit pointers, `pointer_align` 8, `int_max_align` 16, little-endian (Rattle
`logic/semantics/language/src/Target.antt`, `x86_64`; `Layout/Scalars.antt`, `int_layout` at line 78 and
`pointer_layout` at line 130). Solana's Rust toolchain differs on one of them. Platform-tools `v1.59`, its latest
release, builds anza-xyz/rust's tag `solana-tools-v1.59` (`96d65bc2274905d78759be45f7be7389411dfbae`), whose
`compiler/rustc_target/src/spec/base/sbf_base.rs` gives the data layout `e-m:e-p:64:64-i64:64-n32:64-S128`, with no
`i128`; `compiler/rustc_abi/src/lib.rs` then takes `i128`'s alignment from the largest of `i64` to `i128` named, so
a `u128` is aligned to 8 bytes there, and to 16 under `int_max_align` 16. A `repr(C)` struct with a `u128` after a
`u64` is then laid out differently by a Rattle program and a Rust one, which matters wherever both read the same account's
bytes as that struct. If the Solana target takes 8, the layout bridge can't hold, and the tied files are forked.

Atomics. Rattle's statement of a function's code takes each atomic step of MIR as one instruction
(`compiler/backend/refinement/function/README.md`, Limits). `Target.antt` trusts `max_atomic_size` to be at least 4,
asks every atomic that MIR makes one step, up to that size, to be one atomic instruction, and counts adding and
subtracting as one step always; and Rattle's lemmas need `word_bytes ≤ max_atomic_size`
(`logic/contracts/src/Proofs/WordOps.antt`, line 122; `logic/descriptions/src/Linking/HostFacts.antt`, line 29). So the
Solana target needs `max_atomic_size` 8 and `has_fetch` false. sBPF has no atomic opcode, and its programs run on one
thread (`singlethread: true` in Solana's `sbf_base.rs`, which also claims `max_atomic_width: Some(64)`). An atomic
load or store of up to 8 bytes is one sBPF load or store, so it meets Rattle's statement as it is. Only the
read-modify-write steps, swap, compare-exchange and `fetch`, take several instructions, which needs a statement of
ours that allows it on one thread. In Rattle's library, atomics come from `core/src/sync` and the `heap` allocator,
which a Solana program replaces with `bump`, which has none. So the first backend compiles atomic loads and stores,
and refuses read-modify-write atomics until that statement exists.

## Outcomes for the words-level proof
Import: the 25 free files as they are, and the 20 tied ones through bridges. The 20 reach `x86_64` only through
layouts, `max_type_size`, byte order and `has_intrinsic`, or by passing `is_for_x86` on. So a bridge stated for every
type and value of its kind, not for one lemma, carries every tied lemma of that kind, and the four bridges together are
the import's whole cost. That is how the experiment's four samples project to the 20 files.

Patch: a numbered patch to Rattle's proof only, which states the tied lemmas for any target with `x86_64`'s layout
fields instead of for `target ≡ x86_64`. In the 20 tied files, 211 lines in 16 files name the target; outside them,
207 lines in 27 files pass it on, 19 of them `is_for_x86`, and would pass a proof that `x86_64` has those fields. So
the patch changes at least 418 lines, and up to about 1,000 with the proofs that compute with `x86_64`'s values (T0). It
touches no file in `bootstrap/backend/src`, so the compiler that Rattle's bootstrap builds doesn't change, and a
version of the patch is checked by `generate.sh` and `antt check proof` (`bootstrap/BACKEND.md`), with AnTT alone.
The four to six hours of bootstrap on x86-64 Linux come once for each pin, when the toolchain builds Rattle's
compiler, as they do without the patch. In the proof's folder, `grep -hE 'x86_64|is_for_x86|on_x86' FILES | wc -l`
and `grep -lE` with the same pattern print 211 and 16 for the 20 tied importable files, and 207 and 27 for the other
files that `$out/tied` lists.

Fork: copy the words-level proof, and its code, into our tree, and edit the tied files to our target. It keeps
Rattle's licence headers, adds the notice of change that Apache-2.0's section 4 asks of each changed file, and needs
an ADR of its own (STANDARD §3: import, then patch, never copy). It comes last.

The order: import, else patch, else fork.

## What could still not be compiled
| What | Why | Does it matter on Solana? |
|---|---|---|
| Float arithmetic | The bootstrap does it with SSE; sBPF has no float instruction | Judgement: little. Software floats would cost compute units |
| Writable statics and thread locals | No writable segment, and the words' `address_of` reaches only 2^31 bytes above one base, while the heap is 3 · 2^32 above read-only data | Judgement: little, since a program's state arrives in its accounts |
| A function whose frame is too large | 4,096 bytes in the VM's frames, 256 KiB with our own stack | Unmeasured |
| Recursion deeper than 63 calls | The VM's call depth | Judgement: rare |
| What `BACKEND.md` leaves out: a constant through a `dyn`, C function pointers, bit deposit and extract, carryless products, 128-bit widening products and funnel shifts, a value written in steps to one of its own operands, `with_witness`, a generic method of a `dyn`, infinitely many instances | As on x86 | Unmeasured |
| A program over its compute budget | Every local in memory, and words that take several sBPF instructions | Judgement: likely, for large programs. The fast backend's job |

A function over 32,767 instructions still compiles, with chains of jumps. Atomics: see the constraints above.
