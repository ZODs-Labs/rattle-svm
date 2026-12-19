# Claims

Every claim that the public `README.md` makes, with its tier and the evidence for it. Most of the README's claims are
about a compiler and proofs of programs, which don't exist yet, so they are at T0. Its section Where it stands
describes the parts of the model that do exist, each at the tier its evidence reaches. A claim about Rattle cites Rattle's own files at the pinned commit; we have read them, not
run them, so those claims are at T0 too. No claim may say that a proved program never fails or faults on Solana (ADR-0014).

| Claim | Where in the README | Tier | Evidence |
|---|---|---|---|
| Solana programs can be proved with rattle-svm | Title and header image | T0 | None |
| rattle-svm is a compiler from Rattle, Anthropic's verified Rust-like language, to Solana bytecode | Header image, in the present tense | T0 | None. No compiler exists yet |
| rattle-svm targets Solana sBPF v3 | Target badge | T0 | None. No backend exists yet. ADR-0001 chooses sBPF v3 |
| rattle-svm's source language is Rattle | Language badge | T0 | None. No compiler exists yet |
| rattle-svm will compile Rattle to Solana programs, and its build passes only when the program's stated rule is proved | Opening paragraph | T0 | None |
| The project is building its model of Solana, there is no compiler, and there is nothing to install | Status badge; Important note | T0 | True as stated: the model is in `spec/solana/`, and there is no `compiler/`, `library/` or `programs/` |
| Tests tell you that a program worked for the cases someone thought of, and not what happens for every other input | Why, first row of the table | T0 | None |
| An audit tells you what experts found, and not that nothing was missed | Why, second row of the table | T0 | None |
| A verified build tells you that the deployed program matches its source, and not that the source is correct | Why, third row of the table | T0 | None |
| A proof shows that the stated rule holds for every input, and nothing about what the rule doesn't mention | Why | T0 | None |
| A proof doesn't replace an audit; it settles the questions that can be stated exactly | Why, below the table | T0 | None |
| Rattle looks and feels like Rust, with ownership, borrowing, enums and traits | How it works, step 1 | T0 | Rattle's root `README.md`, opening: "a Rust-like, dependently-typed language"; `rattle/docs/GUIDE.md`, opening, on owners, lending with `&` and `&mut`, enums and traits |
| A contract says what must hold for any accounts and any instruction data | How it works, step 2 | T0 | None. ADR-0001 states the design. Rattle's guarantee covers only inputs from which the linked program can start, with room for the loader's statics beside its own (`StartsWith`, in `rattle/logic/guarantees/src/Verified.antt`), so this is wider than what it would state |
| AnTT accepts the proof or the build fails | How it works, step 3 | T0 | `rattle/docs/REFERENCE.md`: "The build fails unless the proofs check". Not run by us |
| rattle-svm turns the same form that was proved into Solana bytecode | How it works, step 4 | T0 | None. ADR-0002 states the design |
| Rattle treats the operating system as a plug-in, a target, a table of system calls and a way to load the input, and Linux is the only one it ships | The idea that makes it different | T0 | `rattle/logic/guarantees/src/Verified.antt`; `rattle/logic/semantics/README.md`, Big ideas |
| Accounts are the program's input, calls to other programs are its system calls, and a contract on `main` covers every transaction that reaches it | The idea that makes it different | T0 | None. ADR-0001 states the design. Rattle's guarantee covers only inputs from which the linked program can start, with room for the loader's statics beside its own (`StartsWith`, in `rattle/logic/guarantees/src/Verified.antt`), so this is wider than what it would state |
| A program can be proved to make only the outside calls it lists | What you will be able to prove: Bounded calls | T0 | None |
| A pool can be proved always able to cover what it owes | What you will be able to prove: Solvency | T0 | None |
| A program can be proved to have no way to pause, mint or change a fee | What you will be able to prove: No hidden controls | T0 | None |
| A launch can be proved to charge everyone in the same batch the same price | What you will be able to prove: Fair launch | T0 | None |
| A creator can be proved unable to sell faster than the published schedule | What you will be able to prove: Locked creator | T0 | None |
| Using an account after another program may have changed it, without reading it again, is to be a compile error | What you will be able to prove | T0 | None |
| A proof can't stop a price from falling or one person from using many wallets, and can't protect against a program whose owner can still replace its code | What you will be able to prove | T0 | None |
| The study of Rattle and of existing work on Solana is done | Roadmap, first item ticked | T0 | Partly: ADR-0001 to ADR-0003 cite the Rattle files that were read. No record here shows the study of other work on Solana |
| The design of the platform model and of how it is checked is done | Roadmap, second item ticked | T0 | ADR-0001 to ADR-0015 and ADR-0017 are accepted, and seams S3, S5, S6 and S7 are frozen. The compiler's seams S1, S2 and S4 are not written yet |
| Rattle is an unaudited research preview that says not to use it in production | FAQ: Can I use it for real money? | T0 | Rattle's root `README.md`: its opening lines and Security considerations |
| rattle-svm will inherit Rattle's status, and nothing built with it should hold real funds before an independent audit | FAQ: Can I use it for real money? | T0 | None |
| lean-svm compiles Lean 4 to Solana and works today | FAQ: How is this different from lean-svm? | T0 | None of ours. We have not run it |
| rattle-svm makes Solana part of its language's own proofs | FAQ: How is this different from lean-svm? | T0 | None. ADR-0001 states the design |
| Rattle proves much of the routine memory safety itself and leaves a list of goals | FAQ: Do I have to write proofs by hand? | T0 | `rattle/docs/GUIDE.md`: "leaves you a list of goals". On Solana, a store into data of an account passed writable that the program cannot change is the library's to prevent, not the proof's (ADR-0014, RQ-PLAT-031) |
| Rattle was designed with AI models helping to write proofs, and its checker doesn't care who wrote them | FAQ: Do I have to write proofs by hand? | T0 | Rattle's root `README.md`, opening, on smarter models that assist; `rattle/docs/THREAT_MODEL.md`, opening, on proofs whose author is careless |
| Solana is not a library on top of the language: accounts are the program's input and calls to other programs its system calls | The idea that makes it different | T0 | ADR-0001 and ADR-0005 design it, and `spec/solana/` states the platform; no program is built on it yet |
| rattle-svm is adding Solana as Rattle's second platform | The idea that makes it different | T1 | `spec/solana/` states the target, limits, loader and system-call table, tested by its facts and the conformance run (RQ-PLAT-002, RQ-PLAT-005, RQ-VER-060). No program is proved on it yet |
| The sketch's first clause limits every outside call to the two transfers it lists, and its second keeps the pool's product | What it will look like, the sketch's comments | T0 | None. The sketch is not code |
| The sketch is a design, not working code, and its syntax will change | What it will look like | T0 | True as stated: no compiler exists |
| The progress of milestones 0 and 1 is as Where it stands says | Where it stands, opening | T0 | `docs/reviews/M0.md` and the tag `m0` for milestone 0; the rows below for milestone 1 |
| Solana's target is written in AnTT, each value with its source | Where it stands, first row | T1 | `spec/solana/src/Target.antt` and its facts and twins, run by `toolchain/check-cases` (RQ-PLAT-002, RQ-PLAT-019 to RQ-PLAT-022) |
| The loader matches all 1,000 serialization cases of Firedancer's conformance suite at a pinned commit: every input allowed, and every buffer hash, memory region, field address and account's data | Where it stands, second row | T1 | `toolchain/check-vectors`, checked by AnTT and rechecked by its slow kernel with no axiom allowed (RQ-VER-060, RQ-VER-062, RQ-PLAT-005, RQ-PLAT-023); the commits are in `verify/vectors/pins`. A hash match holds up to an XXH64 collision |
| Rattle accepts the placement that Agave uses for every input the loader allows, and every such input loads wherever its parts are placed | Where it stands, third row | T2 | `admits` in `theory/host/src/Admission.antt` (RQ-PLAT-026), and `inputs_load` in `theory/host/src/Loading.antt` (the `InputsLoad` part of RQ-PLAT-029), against our model, with no axiom. The rest of RQ-PLAT-029 is not yet proved: the program's own statics ending by 2^34, the layout static's place, and the registers at entry |
| Each system call is a row of Rattle's table with its source, and each signature a program declares fits its row | Where it stands, fourth row | T2 | `spec/solana/src/Table.antt`, and the fits in `theory/fits` (RQ-PLAT-017, RQ-PLAT-027). The rows are not judged against validators (RQ-PLAT-013), and seam S3 lists where each is looser or stricter than Agave |
| Solana's system calls reach Rattle through three numbered patches to a pinned copy, checked by hash | Where it stands, fifth row | T1 | `toolchain/patches/`, `toolchain/copy-rattle` and `toolchain/copy.sha256` (RQ-VER-064, RQ-VER-065, ADR-0012) |
| Two tiny programs, one that exits and one that reads its input, carry Rattle's guarantee on Solana's target, limits, system calls and loader | Where it stands, sixth row | T2 | `exits_is_verified` and `reads_is_verified` in `theory/host/tests/src/Witness.antt` (RQ-PLAT-038), with no premise and no axiom, against our model. They reach Agave's real run only once the rest of RQ-PLAT-029 is proved |
| The compiler, the account library and example programs are not started, and a first proved program is in progress | Where it stands, last row | T0 | True as stated: no `compiler/`, `library/` or `programs/` on the default branch |
| A proof does not promise that a program never fails on Solana: a run can use up its compute budget, and a write to account data the program doesn't own fails there | What you will be able to prove, below the table | T0 | `spec/solana/README.md`, what `IsVerified` does not take (RQ-COMP-009); ADR-0014 and RQ-PLAT-031 |

The README's credits and its statement that the project is independent are statements of fact about people and
organizations, not about what software does, so they carry no tier.
