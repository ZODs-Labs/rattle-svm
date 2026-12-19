# Glossary

The project's words and abbreviations, one meaning each. A new word is added here before it is used, as the
standard asks. Names of standards, formats, licences and organizations, such as JSON, SHA-256, POSIX, AGPL
and NASA, keep their usual meaning and are not listed.

| Word | Meaning |
|---|---|
| ABI | Application binary interface: how code passes arguments, results and registers across a call. Seam S4 is the ABI of the runtime routines |
| Account | A record on Solana's ledger, found by a 32-byte address, with five fields: lamports, data, owner, executable and rent epoch [1, 2]. The accounts of an instruction are a program's input |
| Adapter | The code that connects one outside thing to a port, such as one simulator behind the `Runner` port |
| ADR | Architecture decision record: one decision, its options and its costs. Numbered in the form `ADR-NNNN`, from 0001 |
| Agave | A Solana validator, `anza-xyz/agave`. Its source, at a pinned tag, is what we read for how the runtime behaves |
| AnTT | The proof checker and logic in which Rattle's semantics, contracts and proofs are written. It ships in Rattle's repository |
| Attack | A review in which fresh agents try to break what a milestone built. Each milestone ends with one |
| Backend | The part of the compiler that turns MIR into machine code. We plan two: the reference backend and the fast backend |
| Bank | Agave's state of a validator at one slot: it locks a transaction's accounts, sets its compute budget, runs it through the transaction processor and stores what it changed |
| Bazel | The build system that Rattle uses to verify a crate. Rattle says to go by its exit status [9] |
| Benchmark case | One run that a program's spec in the benchmark fixes: a request, and how its run must end, as trace lines a success prints or the error class of a refusal. Kept in `verify/bench/specs/` (ADR-0018). Not a conformance case |
| Bootstrap backend | Rattle's small backend in AnTT, with a proof, that compiles the Rattle compiler for the first time. Described in `rattle/bootstrap/BACKEND.md` |
| Broken twin | An edited copy of a program that must fail to prove, each for its own reason. It shows that a guarantee depends on the code it is about |
| Builtin | A program that Agave runs as Rust code inside the validator, not as an ELF, such as the system program |
| Cache | The results of earlier AnTT checks, kept for reuse. `antt check` trusts it; a check with `--no-cache` uses none [5] |
| Call table | The system-call table of a platform: for each system call's name, a row that says what memory it touches and which replies it may give |
| Call to another program | A request by one program that the runtime run another. Solana's documents call it a cross-program invocation [2]. In our model it is the invoke event |
| Case | One conformance vector written as AnTT data, with claims about our model on it, each decided by evaluation. Written afresh for each run and never kept, since it copies the vector's data. Seam S7 is their format. Not the cases of `toolchain/check-cases`, each a broken twin beside its harmless twin and the reason it must be refused, nor a benchmark case |
| Checker | The reviewer of a branch, who did not write it and reads it against the standard. This is peer review, not independent verification and validation |
| Claim | A statement that something about a program, a proof or the compiler is true. Every public claim names its tier and is listed with its evidence |
| Commit | A git commit. Its message follows the Commits section of the standard. Only git's word: the event at the end of a successful run is the finish event |
| Comparator | A function of the conformance harness that compares what our model gives for a case with what the case records, and answers `true` or `false`. Seam S7 names five |
| Compute unit | Solana's "smallest unit of measure for consumption of computational resources" [2]. We measure it for every example program |
| Conformance vector | A recorded input and its expected result, kept in `firedancer-io/test-vectors`. Those in its `stable/` folder are the ones that Agave's `master` and Firedancer's `main` branches must both pass [3] |
| Contract | What a function or program promises, stated in Rattle as `requires`, `ensures` and invariants, and proved |
| Crate theorem | What Rattle proves of one crate: given the facts it imports, each of its functions meets its contract, and it gives what it exports. Rattle's compiler states it with the generated logic [13] |
| Cross-check | A second tool run on the same inputs as ours, whose results must equal ours, such as Mollusk's bencher on the benchmark's compute units (RQ-VER-070) |
| Deviation | A rule of the standard that a piece of work does not follow, with the reason, who accepted it and until when. Numbered in the form `DEV-NNN`, from 001 |
| Differential test | A test that runs two independent implementations on the same inputs and compares what they did |
| Elaborator | The part of AnTT that turns source into core terms for the kernel. AnTT trusts it to produce the intended statement [5] |
| ELF | Executable and Linkable Format: the file format of a built program, the `.so` |
| `ensures` | A contract's clause about what holds when a function returns |
| Encoder | The part of the benchmark that writes a spec's instruction in an entrant's own bytes, such as a leading opcode |
| Entrant | An author whose programs the benchmark measures, with one toolchain, from code fetched at a pinned commit, such as rosetta's Rust programs (ADR-0018) |
| Entry | One entrant's program for one program of the suite |
| Error class | What a refusal means in the benchmark, such as `read-only` or `wrong-owner`, whatever number the entry gives it. `verify/bench/specs/README.md` lists them |
| Event | One entry in a run's trace. In Rattle's semantics a system call's request and its reply are each an event [8] |
| Fast backend | The optimizing backend, written in Rattle. It is checked against the reference backend on every build |
| Finding | A fault that a checker or an attacker reports. Once confirmed, it is recorded as a nonconformance |
| Finish event | The event that records the final state of a program's accounts when the program succeeds. A failed run has none. Its row is `finish`'s in `spec/solana` (ADR-0005, as ADR-0011 amends it) |
| Firedancer | A Solana validator, `firedancer-io/firedancer`. Its project publishes the conformance vectors |
| Frame | The memory that one call of a function uses for its locals |
| Front end | The part of Rattle's compiler that lowers source to MIR, which is trusted, since proofs are about the MIR it gives [6] |
| Gate | The benchmark's rule that an entry is measured only if it ends every benchmark case of its program's spec as the case says |
| Generated logic | `rattle/logic/generated`, the library with which Rattle's compiler states a crate theorem. At the pin it gives a crate Linux's signatures and input (ADR-0012) [13] |
| Golden file | A recorded expected output, such as an ELF file or a trace, that a test compares byte for byte |
| Group | A set of the suite's programs that do about as much: micro and core today. Not a tier, which is a claim's evidence |
| Guarantee | A contract proved of a program, with its assumptions. What a proof lets a reader rely on |
| Hand-in | A lane's report when its ticket is done: what it ran, what that printed, and what is not done |
| Hazard | A way the project's output could harm a user, with its cause and its control. Numbered `HZ-1` and up |
| Host fact | A fact about the platform that a crate theorem imports by its number, such as that the target has system calls or that a call fits its row. The link proves each for its host [13] |
| Instruction data | The data that an instruction carries beside the accounts it names, as input for the program [2] |
| Instruction table | The sBPF instructions as data: opcode, operands and meaning. Seam S2. The encoder, the decoder, the printer and the model all read it |
| Invoke event | The event that records a call to another program: which program, which accounts, the data, and the state of each account passed writable as sent and as returned. Its row is `invoke`'s in `spec/solana` (ADR-0005, as ADR-0011 and ADR-0014 amend it) |
| IV&V | Independent verification and validation: verification by an organization that is independent of the developers. We do not have it |
| Kernel | The small part of AnTT that rechecks every term. The fast kernel is the one `antt check` trusts; the slow kernel was verified, and is used to recheck an important result [5] |
| Lamport | Solana's smallest unit of its native token: 0.000000001 SOL [2] |
| Land | To fast-forward the main branch to a branch whose checks and checker have passed |
| Lane | One line of work, on a branch of its own, that runs beside others |
| Layout | The read-only static that the Solana loader gives beside a program's input: a list of the input's statics, and for each position pointers to its account's fields and data and the size of its data when the instruction began. ADR-0011 |
| Linked program | Rattle's `Program`: the crates of a build linked with a `main`, which `IsVerified` judges [8] |
| Loader | What a platform gives a linked program as its input, as more statics. Rattle's `Loader` has `may_give`, `statics` and `exports` [8] |
| Loader twin | A copy of a case whose input is edited into one that no validator gives, so the loader must refuse it. Its counterpart, a comparator twin, puts one recorded value off by one, so its comparator must refuse it. Seam S7 lists both |
| Log event | The event that records the bytes a program logs |
| MC/DC | Modified condition/decision coverage: tests that show each condition in a decision changing its outcome on its own |
| Milestone | A numbered stage of the work, from 0. Each ends with an attack, a review and an annotated tag such as `m1` |
| MIR | Rattle's mid-level intermediate representation: what source is lowered to, what proofs are about, and what backends compile [8] |
| Model | Our description of Solana in AnTT, in `spec/`. It is trusted, so it is tested against real validators |
| Nonconformance | A fault that was found, with its cause, where it should have been caught and the guard added. Numbered in the form `NC-NNN`, from 001 |
| NPR | NASA Procedural Requirements. NPR 7150.2D holds NASA's software engineering requirements |
| Owner | The person who decides for the project: what is published, what is spent, and when a milestone starts or passes |
| Patch | A numbered change to Rattle, one concern each, with its reason at the top, kept in `toolchain/patches/` |
| Patched copy | The pinned Rattle tree with every patch applied, Solana's libraries from `spec/solana` copied in and Rattle's `generate.sh` run, made outside every repository. Its manifest names what it was made from and its own tree hash, and a check runs on it only while the manifest holds (ADR-0012) |
| Pin | To fix a dependency at one exact commit, version or hash, and check it before use |
| Placement | Where each static lies in memory. Rattle lets a run pick any placement that its allocation admits, and a guarantee holds for every one [11]. Solana's is where Agave puts the statics of a program's input (ADR-0011) |
| Platform | What Rattle's logic needs to know about where a program runs: a target, limits and a call table [8], and a loader. Linux is the one Rattle ships [8]. We add Solana |
| Port | An interface that the core of a design owns, behind which adapters connect outside things |
| Program | A Solana program: code on Solana that interprets the instructions sent to it [2]. Rattle's own sense of the word is the linked program |
| Program package | How an example program is laid out: its source, specs, proofs, witness and broken twins. Seam S6 |
| Proof | An AnTT term that the proof checker accepts as showing a statement |
| Proposed | An ADR's status until the owner accepts it. The other statuses are Accepted and Superseded by a later ADR |
| Rattle | Anthropic's verified, Rust-like language and its compiler, `anthropics/rattle`, pinned to one commit |
| Reference backend | The backend written in AnTT, from Rattle's bootstrap backend, that carries the proof. How it is built is ADR-0004 (open) |
| Reference run | A run of a program's MIR in Rattle's interpreter, whose events the run of its `.so` must match |
| Region | A range of the VM's addresses that one piece of memory fills, writable or not. Agave gives a program its input as several: pieces of its serialized buffer, and each account's data [12] |
| Requirement | One testable sentence with "shall", with an ID, a parent, a hazard, a tier and a method. Numbered by area, such as `RQ-PLAT-001` |
| `requires` | A contract's clause about what must hold when a function is called |
| Return-data event | The event that records the bytes a program sets for its caller to read, 1,024 at most, or reads back, by `set_return_data` and `get_return_data` (ADR-0005) |
| `Runner` | The port behind which `verify/` runs a built program |
| Runtime routine | A small routine that compiled code calls for what one instruction can't do, such as 128-bit arithmetic or a call to another program. Seam S4 is their ABI |
| sBPF | Solana's bytecode, which Solana's VM crate runs; that crate grew from a virtual machine for eBPF [7]. We target version 3 of the versions that `doc/bytecode.md` describes [7] |
| Seam | One of seven written interfaces that let lanes work in parallel. It changes only by ADR once frozen |
| Signature | What a crate may assume of one system call: its operands, the buffers it sends and fills, and what it may answer. A `HasCallAs` proof shows that it fits its row of the call table [13] |
| SIMD | A Solana Improvement Document: the form in which improvements to Solana are proposed and recorded, numbered as in SIMD-0001 [4]. Never short for vector instructions here |
| Simulator | The program in `verify/` that runs a built `.so` on given accounts and prints its trace |
| `.so` | The ELF file of a built program: a shared library, in the words of sBPF's documents [7] |
| Static | In Rattle's MIR, a piece of memory with an id, a type, an initial value and a flag that says whether it is writable. A loader gives a linked program's input as more statics [8] |
| Suite | The programs the benchmark measures, with their specs and benchmark cases, as one commit of `verify/bench/specs/` holds them |
| SVM | The Solana Virtual Machine: the parts of a validator that execute transactions, as Agave names them [10]. Never our library, which is the svm library |
| svm library | `library/svm/`, the Rattle crate that programs use. Never the Solana Virtual Machine |
| SWE | A numbered requirement of NPR 7150.2D, such as SWE-052 |
| System call | A request from a program to its platform, by name. Rattle's semantics records each as a request and a reply. Which calls Solana has is stated, with sources, in the model |
| Sysvar | An account whose data the runtime keeps, such as the clock or rent, and which a program may read |
| Target | What Rattle's semantics needs to know about a processor: pointer size, alignment, byte order, atomics, page size, and whether there are system calls, mapping, threads and thread locals [8] |
| Tech Lead | The role that writes tickets, freezes seams, and lands branches |
| Ticket | One piece of work, given to one lane, with what done means |
| Tier | How strong the evidence for a claim is: T0 not run, T1 tested, T2 proved against our model, T3 proved to the bytes. The standard defines each |
| Trace | The events of one run, in order. Our trace format, seam S5, has one JSON object per line |
| Trailer | A `Key: value` line in the last paragraph of a commit message. Ours are `Req`, `Hazard`, `Verified`, `ADR` and `Deviation` |
| Transaction processor | Agave's loop that runs transactions: it loads their accounts, checks the fee payer, runs each instruction's program, and reports logs, calls and the accounts changed. The crate `solana-svm` |
| Trusted base | What must be believed without proof. Each part is listed with the reason it is believed |
| Validator | A full participant in a Solana network that produces new blocks [2]. Agave and Firedancer each have one, and the development branches of both must pass the stable conformance vectors [3] |
| Verdict | AnTT's answer on whether a crate's proofs hold |
| Verification method | How a requirement is shown to hold: Proof, Test, Analysis or Inspection |
| VM | Virtual machine. Solana's VM crate is `solana-sbpf`, from `anza-xyz/sbpf` [7] |
| Witness | One concrete run that meets all of a guarantee's assumptions, which shows they can hold |
| Words | The small language of 64-bit words between MIR and sBPF instructions, from Rattle's bootstrap backend [8]. Seam S1 |

## Sources

1. `solana-foundation/solana-com` at `8d9c6c5cf346f97870dfb5c413e6a70e97b72f07`:
   `apps/docs/content/docs/en/core/accounts/account-structure.mdx`.
2. The same commit: `apps/docs/content/docs/en/references/terminology.mdx`, entries account, compute units and
   lamport.
3. `firedancer-io/test-vectors` at `6255a657ab11f9ccdebd12888b14583be3621605`: `README.md`, Overview.
4. `solana-foundation/solana-improvement-documents` at `a00e2e24029c81a2383fc142fb374971e25886be`: `README.md`.
5. `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: `antt/README.md`, its opening and Trusted
   base, and `antt/docs/layout.md`, Build, test, try.
6. The same commit: `rattle/docs/THREAT_MODEL.md`, What is trusted.
7. `anza-xyz/sbpf` at `f2645a677fbdf16f7e9724a9e3518a85e1678da9`: `README.md`, `Cargo.toml`, `doc/bytecode.md` and
   `doc/syscalls.md`.
8. `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: `rattle/logic/semantics/README.md`, its
   opening and Big ideas; `rattle/logic/guarantees/src/Verified.antt`; `rattle/logic/descriptions/src/Use.antt`;
   `rattle/logic/semantics/language/src/Target.antt` and `Syntax.antt` beside it;
   `rattle/logic/semantics/denotation/src/Platform.antt`; `rattle/bootstrap/backend/src/Words.antt`.
9. The same commit: `rattle/docs/REFERENCE.md`, A crate.
10. `anza-xyz/agave` at tag `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`: `svm/doc/spec.md`,
    Introduction.
11. `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`:
    `rattle/logic/semantics/machine/src/Statics.antt`, `Placement`, and `rattle/logic/semantics/memory/src/Memory.antt`,
    `allocate`.
12. `anza-xyz/agave` at tag `v4.5.0`, commit `889c59a6add6f8f9ee10aa604d8efd93cd788353`:
    `program-runtime/src/serialization.rs`, `Serializer`.
13. `anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`: `rattle/logic/descriptions/src/Crate.antt`,
    `CrateIsProved`; `rattle/logic/descriptions/src/Linking/HostFacts.antt`; `rattle/logic/specs/src/SystemCalls.antt`,
    `CallSignature` and `HasCallAs`; `rattle/logic/generated/src/Linking.antt`.
