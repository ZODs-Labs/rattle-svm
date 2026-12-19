# Requirements

Each row is one testable requirement. Tables are grouped by area, one table under each heading, with these columns:

- **ID**: `RQ-<AREA>-<NNN>`, with three digits from `001`. The areas are `PLAT` for the model of Solana as a Rattle
  platform and the programs proved on it, `COMP` for the compiler, `LIB` for the svm library, and `VER` for
  everything that verifies: `verify/`, `tools/` and the proof toolchain. An ID is never reused or renumbered.
- **Requirement**: one sentence that a test, proof, analysis or inspection can settle. No cell holds a `|`.
- **Parent**: the one requirement it refines, or `—` for a requirement at the top.
- **Hazard**: one or more hazards of `HAZARDS.md` that it guards against.
- **Tier**: the tier that its verification is to reach, `T0` to `T3`, as the standard defines them. It is a target,
  not a claim: what has been verified, and by what, is in `TRACE.md`, and a requirement with no test or proof there
  is not verified yet. A requirement verified only by Inspection or Analysis is at `T0`.
- **Method**: one or more of `Proof`, `Test`, `Analysis` and `Inspection`.

A requirement is never deleted. One that no longer applies starts its sentence with `Withdrawn:` and keeps its ID.
The trace links each requirement to its tests, proofs, commits and nonconformances.

## Platform

| ID | Requirement | Parent | Hazard | Tier | Method |
|---|---|---|---|---|---|
| RQ-PLAT-001 | `spec/solana/` shall give Rattle's `IsVerified` a target, limits, a system-call table and a loader for Solana, and AnTT shall check them with no axiom and no hole. | — | HZ-2 | T1 | Test, Inspection |
| RQ-PLAT-002 | The Solana target shall have 64-bit pointers, little-endian byte order and system calls, and no mapping, threads or thread locals. | RQ-PLAT-001 | HZ-2 | T1 | Test, Inspection |
| RQ-PLAT-003 | Every value of the Solana target, and every rule of its loader and system-call table, shall name its source at a pinned commit, in Agave, Solana's VM crate, Solana's Rust toolchain or Rattle, and the ADR that decided it where one did. A value that no source fixes shall be stated as open, with the condition it is chosen to meet. | RQ-PLAT-001 | HZ-2 | T0 | Inspection |
| RQ-PLAT-004 | The Solana loader shall give a program its serialized accounts and instruction data as statics in the byte layout in which a validator passes them to the program, read-only wherever a validator maps them read-only and the instruction passes them read-only. | RQ-PLAT-001 | HZ-2 | T1 | Test, Inspection |
| RQ-PLAT-005 | The Solana loader shall allow every serialized input that a validator gives a program in the conformance vectors that we use. | RQ-VER-023 | HZ-2 | T1 | Test |
| RQ-PLAT-006 | The Solana loader shall allow an input with no accounts, an input with empty instruction data, and an input in which one account is passed twice. | RQ-PLAT-004 | HZ-2, HZ-3 | T1 | Test |
| RQ-PLAT-007 | The Solana system-call table shall describe a program's whole effect on Solana as four kinds of event: the log event, the invoke event, the return-data event and the finish event. | RQ-PLAT-001 | HZ-2, HZ-6 | T0 | Inspection |
| RQ-PLAT-008 | A log event shall carry exactly the bytes that the program logged. | RQ-PLAT-007 | HZ-2 | T1 | Test |
| RQ-PLAT-009 | An invoke event shall carry the program called, the accounts passed with their signer and writable flags, the instruction data, and the state of each account passed writable as sent and as returned. The data of an account passed read-only, which no call can change, is the input's. | RQ-PLAT-007 | HZ-2, HZ-6 | T1 | Test, Inspection |
| RQ-PLAT-010 | A finish event shall carry the final state of every account that the program was given. | RQ-PLAT-007 | HZ-2 | T1 | Test |
| RQ-PLAT-011 | On the Solana platform, a run that succeeds shall end with exactly one finish event, and a run that fails shall have none. | RQ-PLAT-007 | HZ-1, HZ-2 | T2 | Proof, Test |
| RQ-PLAT-012 | The Solana system-call table shall have a row for `report`, the system call for a panic's text that every Rattle target has. | RQ-PLAT-001 | HZ-2 | T1 | Test |
| RQ-PLAT-013 | Each row of the Solana system-call table shall allow every reply that a validator gives to its system call in the conformance vectors that we use. | RQ-VER-023 | HZ-2 | T1 | Test |
| RQ-PLAT-014 | A hand-written MIR counter shall be proved on the Solana platform so that every run that returns success has no invoke event and ends with a finish event in which the 64-bit count at the start of its first account's data is one more and every other byte of every account is unchanged, an account passed twice being one account, counted once; and so that a run ends with no finish event when it has no account, when that account is read-only or owned by another program, when its data is shorter than 8 bytes, or when the count is at its largest value. | RQ-PLAT-001 | HZ-3 | T2 | Proof |
| RQ-PLAT-015 | The counter's guarantee shall have a witness that the loader allows and on which the counter succeeds, and broken twins that each fail to prove. | RQ-PLAT-014 | HZ-3 | T2 | Proof, Test |
| RQ-PLAT-016 | Each row of the Solana system-call table shall refuse every reply in a kept set of replies that no validator gives and that the row exists to refuse. | RQ-PLAT-013 | HZ-2 | T1 | Test |
| RQ-PLAT-017 | Each system call that a crate may declare shall be proved to fit its row of the Solana system-call table. | RQ-PLAT-007 | HZ-2 | T2 | Proof |
| RQ-PLAT-018 | The Solana loader shall serialize each place with the flags that the instruction gives it, allowing any flags that the places of one account share, the invoked program's own account writable among them; and `spec/solana` shall state that a top-level instruction compiled alone gives each place the OR of its account's places' flags, and makes the invoked program's own account read-only unless the upgradeable loader is the program or one of the instruction's accounts. | RQ-PLAT-005 | HZ-2 | T1 | Test |
| RQ-PLAT-019 | The Solana target shall align a pointer to 8 bytes, and an integer to the smaller of its size and 8 bytes. | RQ-PLAT-001 | HZ-1, HZ-2 | T1 | Test, Inspection |
| RQ-PLAT-020 | The Solana target shall take 8 bytes as the widest atomic that is one instruction, and count no fetch as one instruction beyond the adding and subtracting that Rattle counts on every target. | RQ-PLAT-001 | HZ-1 | T1 | Test, Inspection |
| RQ-PLAT-021 | The Solana target shall give 4,096 bytes as its page size. | RQ-PLAT-001 | HZ-2 | T1 | Test, Inspection |
| RQ-PLAT-022 | The Solana target shall meet every condition that Rattle's logic asks of a target, and facts 0 and 1, which every function asks of its host. | RQ-PLAT-001 | HZ-1 | T1 | Test |
| RQ-PLAT-023 | The Solana loader's statics shall give every serialized input in the conformance vectors that we use the regions, the fields' addresses and the buffer hash that the vector records, and data regions that hold each account's own bytes. | RQ-PLAT-004 | HZ-2 | T1 | Test |
| RQ-PLAT-024 | The Solana loader shall refuse each input in a kept set of inputs that no validator gives, one for each clause it has to refuse. | RQ-PLAT-005 | HZ-2 | T1 | Test |
| RQ-PLAT-025 | For every conformance vector that we use, the Solana loader shall refuse each loader twin that the case writer makes, and each comparator of the conformance harness shall refuse its off-by-one twin. | RQ-PLAT-005 | HZ-2 | T1 | Test |
| RQ-PLAT-026 | `spec/solana` shall state, for each input that the loader allows, the VM address at which Agave v4.5.0 places each static of the input, and it shall be proved that Rattle's `add_static` places each static of the input at that address, with its type's layout, after blocks that end by 2^34. | RQ-PLAT-004 | HZ-2, HZ-3 | T2 | Proof, Test |
| RQ-PLAT-027 | The patched generated logic shall give a crate the signature of each row of Solana's system-call table, and of no other system call. | RQ-PLAT-017 | HZ-2 | T1 | Test |
| RQ-PLAT-028 | The Solana loader shall allow an input at each bound that Agave v4.5.0 checks: 10,240 bytes of instruction data, 255 places, 10 MiB of data in an account, and a balance of 2^64 − 1. | RQ-PLAT-005 | HZ-2 | T1 | Test |
| RQ-PLAT-029 | It shall be proved that Rattle's initial memory starts for every input that the Solana loader allows: the rest of `add_static`'s checks, the program's own statics ending by 2^34, the layout static's place, and the registers at entry. This includes `InputsLoad`, which the link asks of a loader: that some input the loader allows starts any program that fits, and that every input that starts it loads wherever its statics are placed. | RQ-PLAT-026 | HZ-3 | T2 | Proof |
| RQ-PLAT-030 | The conformance harness in `theory/conformance` shall declare seam S7's types and comparators, build the loader's input from a case field by field and compile it as the vectors' harnesses do, and decide each comparator from the loader's interface alone with an XXH64 that gives xxHash's published values. It shall refuse a case that records any value the comparator reads otherwise than the model gives it. | RQ-PLAT-005 | HZ-2 | T1 | Test |
| RQ-PLAT-031 | `library/svm`'s safe interface shall store into an account's data only when the program can change it: the account passed writable and owned by the program. | RQ-PLAT-001 | HZ-2 | T1 | Test, Inspection |
| RQ-PLAT-032 | The backend and `library/svm` shall make every `finish` that a program makes send exactly the layout's list of the input's statics, and let no store into the input and no system call follow its reply; the backend shall compile `finish` to no instruction only where both hold. | RQ-PLAT-010 | HZ-2 | T1 | Test, Inspection |
| RQ-PLAT-033 | The layout's format shall have one definition, through which the loader writes the layout and the system-call rows read it. | RQ-PLAT-004 | HZ-2 | T1 | Test, Inspection |
| RQ-PLAT-034 | It shall be proved that the loader gives at most 4n + 4 statics for an input of n places, so that the layout's list stays within the 1,024 buffers that `invoke`'s signature allows. | RQ-PLAT-026 | HZ-3 | T2 | Proof |
| RQ-PLAT-035 | It shall be proved that a crate's call to `invoke` through its signature can be made: that the list it passes is the layout's, holds at most 1,024 statics, and gives the call a whole share of each. | RQ-PLAT-017 | HZ-3 | T2 | Proof |
| RQ-PLAT-036 | Solana's limits shall let types nest 128 deep, the default of Rattle's compiler, and `spec/solana/README.md` shall name each limit of sBPF and Agave that `IsVerified` does not take, with its source. | RQ-PLAT-001 | HZ-2 | T1 | Test, Inspection |
| RQ-PLAT-037 | The Solana loader's layout shall hold the program's own key and the start and size of the instruction data, at the word indexes that its one definition gives. | RQ-PLAT-004 | HZ-2 | T1 | Test |
| RQ-PLAT-038 | `theory/host` shall give Rattle's statements route a known host for Solana's target, limits, system-call table and loader, whose call facts are the fits of `theory/fits`, which assumes nothing, and which admits exactly the programs with 8-byte words, no static whose id is among the input's, and room beside the smallest input. | RQ-PLAT-001 | HZ-2, HZ-3 | T2 | Proof, Test |
| RQ-PLAT-039 | `spec/solana` shall give the model of an input that `main`'s claim reads, from which the input reads back whole. | RQ-PLAT-001 | HZ-2, HZ-6 | T2 | Proof |
| RQ-PLAT-040 | It shall be proved that Rattle's start, in the patched copy, gives `main`, whole, each static of the input that a reply may fill, and every thread a readable share of the layout and of every other static of the input, with the input's static 2001 typed as Solana's layout (ADR-0016). | RQ-PLAT-029 | HZ-2, HZ-3 | T0 | Proof |

## Compiler

| ID | Requirement | Parent | Hazard | Tier | Method |
|---|---|---|---|---|---|
| RQ-COMP-001 | The first backend shall reuse Rattle's steps from MIR to the words language at the pinned commit, and compile below the words with code of our own. | — | HZ-1 | T0 | Inspection |
| RQ-COMP-002 | The backend shall refuse, naming the item, a program with float arithmetic, a writable static, a thread local or a read-modify-write atomic. | RQ-COMP-001 | HZ-1 | T1 | Test |
| RQ-COMP-003 | Every compiled function shall check at entry that its frame fits in the stack region, and abort otherwise without writing outside it. | RQ-COMP-001 | HZ-1 | T1 | Test |
| RQ-COMP-004 | The linker shall place every item that the words address within 2^31 bytes of address 0. | RQ-COMP-001 | HZ-1 | T1 | Test |
| RQ-COMP-005 | The ELF shall load under the strict sBPF v3 parser of the `solana-sbpf` version that Agave's pinned release uses: read-only data at 0, code at 2^32, nothing writable. | RQ-COMP-001 | HZ-1, HZ-4 | T1 | Test |
| RQ-COMP-006 | Every function item shall have a place within 2^31 bytes of the read-only data, and an indirect call shall reach the code at that place plus the window's shift. | RQ-COMP-001 | HZ-1 | T1 | Test |
| RQ-COMP-007 | Nothing that a reference or a function pointer can name shall be placed at address 0. | RQ-COMP-001 | HZ-1 | T1 | Test, Inspection |
| RQ-COMP-008 | The runtime routine for `invoke` shall fail the instruction before Agave runs it when the layout or the list is not the loader's, a callee's or a meta's place is at or past the layout's count, the metas are not in 4-byte units, or the seeds are not in the flat form that seam S3 gives. | RQ-COMP-001 | HZ-2 | T1 | Test |
| RQ-COMP-009 | The backend shall compile every program so that a run that reaches sBPF's frame of 4,096 bytes, its call depth of 64, the heap that the transaction requests or its compute units fails the instruction there, having loaded or stored nothing outside the memory that the program's MIR reaches. | RQ-COMP-001 | HZ-1, HZ-2 | T1 | Test, Inspection |

## Verification

| ID | Requirement | Parent | Hazard | Tier | Method |
|---|---|---|---|---|---|
| RQ-VER-001 | The repository shall check by machine every rule of `docs/STANDARD.md` that a machine can check, and `docs/STANDARD.md` shall say which rules are checked by hand. | — | HZ-1, HZ-6 | T1 | Test, Inspection |
| RQ-VER-002 | `check-layers` shall refuse a tracked file in a folder that has no row in the dependency table of `docs/ARCHITECTURE.md`. | RQ-VER-001 | HZ-1 | T1 | Test |
| RQ-VER-003 | `check-layers` shall refuse a Rust package whose path dependency, workspace member or patch lies in a folder that its own folder may not import. | RQ-VER-001 | HZ-1 | T1 | Test |
| RQ-VER-004 | `check-layers` shall judge an AnTT file by the mounts of its project's `antt-project.json`, and shall refuse an AnTT file outside a project, any Rattle or Bazel file, and any `.rs` file outside a Cargo package, until it can read their imports. | RQ-VER-001 | HZ-1 | T1 | Test |
| RQ-VER-005 | `check-trace` shall fail when `docs/assurance/TRACE.md` differs from the file that it generates from the requirements, the hazards, the nonconformances, the doc lines of tests and proofs, and the commit trailers. | RQ-VER-001 | HZ-6 | T1 | Test |
| RQ-VER-006 | `check-trace` shall refuse a requirement row that breaks the format of `REQUIREMENTS.md`, a duplicate ID, a cycle of parents, and any citation of a requirement, hazard, ADR or deviation that does not exist. | RQ-VER-001 | HZ-6 | T1 | Test |
| RQ-VER-007 | `check-commits` shall refuse a commit after `83d1e2e` whose message breaks the form of the Commits section, a merge commit, a `wip:`, `fixup!` or `squash!` commit, and a history that does not contain `83d1e2e`, and shall warn when a commit changes more than 200 lines. | RQ-VER-001 | HZ-1 | T1 | Test |
| RQ-VER-008 | `check-comments` shall refuse, in comments, requirement IDs outside tests and proofs, the markers that the Comments section forbids, dates, local paths, commented-out code and blocks of more than three lines, and shall refuse ticket IDs in any tracked text file. | RQ-VER-001 | HZ-6 | T1 | Test |
| RQ-VER-009 | `check-private` shall refuse any word from the list named by `RATTLE_SVM_PRIVATE_WORDS` in a tracked file's path or content or in any commit's message or identity, and any tracked `*.local.md` file; without a readable list, it shall report SKIPPED. | RQ-VER-001 | HZ-7 | T1 | Test |
| RQ-VER-010 | `check-all` shall run every check, print which ran, passed, failed or were skipped, and succeed only when every check ran and passed. | RQ-VER-001 | HZ-1, HZ-6 | T1 | Test |
| RQ-VER-011 | Every proof verdict shall come from an AnTT built from pinned sources whose commit is verified before the build. | — | HZ-5, HZ-7 | T1 | Test |
| RQ-VER-012 | The toolchain build shall refuse a Rattle checkout at any commit other than the one in `toolchain/rattle.rev`, or with local changes. | RQ-VER-011 | HZ-7 | T1 | Test |
| RQ-VER-013 | The toolchain build shall fetch only what is pinned: the container image by digest, Rust by toolchain version, crates by lock file, and every other source by commit. | RQ-VER-011 | HZ-7 | T1 | Test, Inspection |
| RQ-VER-014 | The built AnTT shall refuse each proof in a kept set of known false proofs. | RQ-VER-011 | HZ-5 | T1 | Test |
| RQ-VER-015 | The built AnTT shall be compiled with integer overflow checks on. | RQ-VER-011 | HZ-5 | T1 | Test, Inspection |
| RQ-VER-016 | Two clean builds of the toolchain shall give the same verdicts on the same inputs. | RQ-VER-011 | HZ-5, HZ-7 | T1 | Test |
| RQ-VER-017 | AnTT's slow, separately verified kernel shall recheck every published verdict. | RQ-VER-011 | HZ-5 | T1 | Test |
| RQ-VER-018 | `verify/` shall run a built program on given accounts and instruction data and print what it did in the trace format of seam S5. | — | HZ-1, HZ-2 | T1 | Test |
| RQ-VER-019 | A trace shall record the input, every log, every call to another program, the result, the final state of every account and the compute units used. | RQ-VER-018 | HZ-1 | T1 | Test |
| RQ-VER-020 | The trace of a failed run shall name the error that the runtime gave. | RQ-VER-018 | HZ-1 | T1 | Test |
| RQ-VER-021 | The same input shall give the same trace, byte for byte, on every run. | RQ-VER-018 | HZ-1 | T1 | Test |
| RQ-VER-022 | `verify/` shall share no code with the code that it judges, and shall decode instructions only with Solana's own VM crate. | RQ-VER-018 | HZ-1 | T1 | Test, Inspection |
| RQ-VER-023 | Our model of Solana shall allow every behaviour that real validators show on the conformance vectors that we use. | — | HZ-2 | T1 | Test |
| RQ-VER-024 | The vector fetch shall refuse any download whose commit or hash differs from the pinned one, and shall never place vectors inside the repository. | RQ-VER-023 | HZ-7 | T1 | Test |
| RQ-VER-025 | The vector reader shall read, or refuse with a stated reason, every serialization case, and report the counts. | RQ-VER-023 | HZ-2 | T1 | Test |
| RQ-VER-026 | Every Rust workspace shall keep in the repository the lint levels that the standard asks for, and set clippy's limits for a function to 60 lines and four parameters. | RQ-VER-001 | HZ-1 | T1 | Test, Inspection |
| RQ-VER-027 | No file of code shall hold more than 400 lines without its tests, unless it is a table or a proof, and no folder of code shall hold more than twelve files. | RQ-VER-001 | HZ-1 | T0 | Inspection |
| RQ-VER-044 | `check-layers` shall refuse an absolute path in a Cargo manifest or an AnTT project file, except an AnTT path below `/rattle/` that a part of Rattle named on its row holds, `/rattle/` being the pinned Rattle checkout inside the toolchain's container. | RQ-VER-003 | HZ-1, HZ-7 | T1 | Test |
| RQ-VER-045 | A finding of `check-private` shall never print a private word, and shall print a path that holds one with the word masked. | RQ-VER-009 | HZ-7 | T1 | Test |
| RQ-VER-043 | Two clean builds of the toolchain shall give the same bytes. | RQ-VER-011 | HZ-4, HZ-7 | T1 | Test |
| RQ-VER-040 | The runner shall print no trace when the calls that the runtime recorded do not pair one for one, by program and depth, with the runtime's invoke log entries. | RQ-VER-019 | HZ-1 | T1 | Test |
| RQ-VER-041 | The runner shall print no trace when the runtime holds different account states after a failed run than before it. | RQ-VER-020 | HZ-1, HZ-2 | T1 | Test |
| RQ-VER-042 | The runner shall refuse an input account that has zero lamports together with any data, an owner other than the all-zero key, or the executable flag. | RQ-VER-018 | HZ-2 | T1 | Test |
| RQ-VER-046 | `verify/` shall keep beside its recorded traces a record of the environment that made them, and a test shall fail when the runner's environment differs from it. | RQ-VER-021 | HZ-7 | T1 | Test |
| RQ-VER-047 | The vector fetch shall refuse a checkout that holds a link, a special file, or a path with a character outside `A-Z a-z 0-9 . _ + = @ -`. | RQ-VER-024 | HZ-7 | T1 | Test |
| RQ-VER-057 | The vector fetch shall run git without a graft file, replace refs, the system and global git configuration, or the caller's git environment variables. | RQ-VER-024 | HZ-7 | T1 | Test |
| RQ-VER-058 | `check-trusted` shall refuse a tracked file in `spec/` that no row of `TRUSTED.md` names by its path or by a folder below `spec/` that holds it, and a path written as the first word of a code span in a row of `TRUSTED.md` that git does not track. | RQ-VER-001 | HZ-2, HZ-6, HZ-7 | T1 | Test |
| RQ-VER-053 | The runner shall refuse a request that sets the state of a program, its program data or a sysvar, and the trace's `elf_sha256` shall be the hash of the ELF that ran. | RQ-VER-019 | HZ-1, HZ-6 | T1 | Test |
| RQ-VER-054 | The runner shall refuse a compute unit limit above the largest one a validator accepts. | RQ-VER-018 | HZ-2 | T1 | Test |
| RQ-VER-055 | `run-antt` shall refuse to run a checker whose SHA-256 differs from the one pinned in the repository. | RQ-VER-011 | HZ-5, HZ-7 | T1 | Test |
| RQ-VER-056 | Every build and run of the toolchain shall name its container platform, and refuse a platform for which the repository pins no checker. | RQ-VER-013 | HZ-7 | T1 | Test |
| RQ-VER-059 | `toolchain/check-cases` shall fail unless an AnTT project and its tests are accepted and each case below it is refused, with status 1, for the words in its reason, beside a harmless twin that is accepted. It shall refuse a case whose reason is missing or empty, and print the number of cases it found. | RQ-VER-014 | HZ-5, HZ-6 | T1 | Test |
| RQ-VER-060 | The conformance command shall write a case for every vector that the reader reads, check every case with AnTT into an empty cache of its own, and recheck that cache with the slow kernel. It shall fail unless the reader's counts equal those recorded for the pinned vectors, the report's modules, admitted declarations and files that are no modules match the reader's counts, and the refused (vector, claim) pairs, each with the digest of its message, equal the list of known refusals in `verify/`. | RQ-VER-023 | HZ-2, HZ-5 | T1 | Test |
| RQ-VER-061 | The case writer shall write only into new folders outside every repository, and the conformance command shall remove them after the run and refuse to run while `theory/` or `spec/` holds any change, untracked or ignored file that is not committed. | RQ-VER-024 | HZ-7 | T1 | Test |
| RQ-VER-062 | The conformance command shall recheck, with the slow kernel in one call, every module file of the run's cache but those of modules with a refused claim, allowing exactly the native extensions that the cases' project names and no axiom. It shall fail unless that call passes, its line for the cache counts every such file and leaves none unchecked, it counts the items checked, and the cache holds the file of every case module with no refused claim. | RQ-VER-017 | HZ-5 | T1 | Test |
| RQ-VER-063 | The case writer shall write each case, its claims and its twins as seam S7 fixes them. | RQ-VER-060 | HZ-2 | T1 | Test |
| RQ-VER-064 | The toolchain shall make the patched copy of Rattle from the commit that `toolchain/rattle.rev` pins, after `check-rattle` has verified the checkout, run Rattle's `generate.sh` on it, and write a manifest of its inputs and its tree hash. It shall make no copy, and leave none behind, when the archive's tree hash is not the pinned one, a patch does not apply exactly, a library of `spec/solana` has no place made for it or has its `src/` written by a patch, the project file a patch gives that library holds anything but a name, mounts below Rattle's logic or AnTT's library, and native extensions that `tools/allowed-native-extensions.txt` allows, `generate.sh` fails, or the copy's folder exists or lies inside a repository. | RQ-VER-012 | HZ-7 | T1 | Test |
| RQ-VER-065 | `toolchain/run-antt` shall refuse a copy of Rattle whose tree hash is not the one that `toolchain/copy.sha256` pins for its platform, or whose manifest differs from the commit that `toolchain/rattle.rev` pins, the SHA-256 of each patch in `toolchain/patches/` and the tree hash of each folder of `spec/solana` copied into it, as they are when it runs. | RQ-VER-012 | HZ-7 | T1 | Test |
| RQ-VER-066 | `toolchain/run-antt` shall run a folder of this repository at its place below `/work`, and with `--mount-repository` shall mount the repository below `/repo`. In both it shall mount, read only and each at its place, only the top-level entries that git tracks at `HEAD`, listed by git without the caller's configuration, so that a project may mount another folder of the repository by a relative path and the container sees no `.git` and no untracked top-level file. It shall refuse a folder below a top-level entry that git does not track. | RQ-VER-011 | HZ-5, HZ-7 | T1 | Test |
| RQ-VER-067 | `toolchain/run-antt` shall create its container by name before it starts it, and on SIGTERM, SIGINT or SIGHUP remove that container and its temporary folder. | RQ-VER-011 | HZ-7 | T1 | Test |
| RQ-VER-068 | The benchmark shall measure an entry only if it gives every case of its program's written spec, success and each refusal, its expected account effects or error class on the pinned runtime, and shall list an entry that fails a case as failing, with the case. | RQ-VER-001 | HZ-6 | T1 | Test |
| RQ-VER-069 | The benchmark shall fetch every entrant at a pinned commit and hash outside the repository and build it in a pinned container, and every number it publishes shall name the entrant's commit, the toolchain's version and the runtime's release. | RQ-VER-001 | HZ-6, HZ-7 | T1 | Test, Inspection |
| RQ-VER-070 | Mollusk's bencher and the benchmark's runner shall give the same compute units on one program of each group of the suite, before any number is published. | RQ-VER-001 | HZ-6 | T1 | Test |
| RQ-VER-071 | The benchmark shall record, for each entry that passes the gate, its compute units on each benchmark case, the bytes of its `.so` file and of its `.text` section, and its ELF's sBPF version. | RQ-VER-001 | HZ-6 | T1 | Test |
| RQ-VER-072 | The runner shall run programs on the Agave release that the conformance vectors' citations name. | RQ-VER-018 | HZ-2 | T0 | Test, Inspection |
| RQ-VER-073 | `verify/` shall lay out every pinned serialization vector with the runner's own Agave serializer, as the vector expects. | RQ-VER-023 | HZ-2 | T0 | Test |
| RQ-VER-048 | `check-proofs` shall refuse an axiom, a hole, or an enabled native extension in our tree unless a list in the repository allows it for that file. | RQ-VER-001 | HZ-3, HZ-5 | T1 | Test |
| RQ-VER-049 | `check-trace` shall count a Verifies line only on a test that runs: not ignored, and in a file that its build reaches. | RQ-VER-001 | HZ-6 | T1 | Test |
| RQ-VER-050 | `check-layers` shall judge every path in an AnTT project file, refuse one that leads out of the repository, and allow a mount of the pinned Rattle only where the row names the part of Rattle that holds it. | RQ-VER-004 | HZ-1 | T1 | Test |
| RQ-VER-051 | `check-private` shall find an entry of the private-word list wherever a text holds its runs of letters and digits in order, separated by any run of other characters, line breaks included. | RQ-VER-009 | HZ-7 | T1 | Test |
| RQ-VER-052 | Every git command that the checks run shall ignore replace refs, grafts, the system and global git configuration, and the caller's git environment variables. | RQ-VER-001 | HZ-1, HZ-7 | T1 | Test |
