# Claims

Every claim that the public `README.md` makes, with its tier and the evidence for it. The README's claims are about a
compiler, a model and proofs, none of which exists yet, so every claim is at T0. A claim about Rattle cites Rattle's own files at the pinned commit; we have read them, not
run them, so those claims are at T0 too. No claim may say that a proved program never fails or faults on Solana (ADR-0014).

| Claim | Where in the README | Tier | Evidence |
|---|---|---|---|
| Solana programs can be proved with rattle-svm | Title and header image | T0 | None |
| rattle-svm is a compiler from Rattle, Anthropic's verified Rust-like language, to Solana bytecode | Header image, in the present tense | T0 | None. No compiler exists yet |
| rattle-svm targets Solana sBPF v3 | Target badge | T0 | None. No backend exists yet. ADR-0001 (Proposed) chooses sBPF v3 |
| rattle-svm's source language is Rattle | Language badge | T0 | None. No compiler exists yet |
| rattle-svm will compile Rattle to Solana programs, and its build passes only when the program's stated rule is proved | Opening paragraph | T0 | None |
| The project is at the design stage, and there is nothing to install | Status badge; Important note | T0 | The repository holds documents and no compiler, model or program |
| Tests tell you that a program worked for the cases someone thought of, and not what happens for every other input | Why, first row of the table | T0 | None |
| An audit tells you what experts found, and not that nothing was missed | Why, second row of the table | T0 | None |
| A verified build tells you that the deployed program matches its source, and not that the source is correct | Why, third row of the table | T0 | None |
| A proof shows that the stated rule holds for every input, and nothing about what the rule doesn't mention | Why | T0 | None |
| A proof doesn't replace an audit; it settles the questions that can be stated exactly | Why, below the table | T0 | None |
| Rattle looks and feels like Rust, with ownership, borrowing, enums and traits | How it works, step 1 | T0 | Rattle's root `README.md`, opening: "a Rust-like, dependently-typed language"; `rattle/docs/GUIDE.md`, opening, on owners, lending with `&` and `&mut`, enums and traits |
| A contract says what must hold for any accounts and any instruction data | How it works, step 2 | T0 | None. ADR-0001 (Proposed) states the design. Rattle's guarantee covers only inputs from which the linked program can start, with room for the loader's statics beside its own (`StartsWith`, in `rattle/logic/guarantees/src/Verified.antt`), so this is wider than what it would state |
| AnTT accepts the proof or the build fails | How it works, step 3 | T0 | `rattle/docs/REFERENCE.md`: "The build fails unless the proofs check". Not run by us |
| rattle-svm turns the same form that was proved into Solana bytecode | How it works, step 4 | T0 | None. ADR-0002 (Proposed) states the design |
| Rattle treats the operating system as a plug-in, a target, a table of system calls and a way to load the input, and Linux is the only one it ships | The idea that makes it different | T0 | `rattle/logic/guarantees/src/Verified.antt`; `rattle/logic/semantics/README.md`, Big ideas |
| Accounts are the program's input, calls to other programs are its system calls, and a contract on `main` covers every transaction that reaches it | The idea that makes it different | T0 | None. ADR-0001 (Proposed) states the design. Rattle's guarantee covers only inputs from which the linked program can start, with room for the loader's statics beside its own (`StartsWith`, in `rattle/logic/guarantees/src/Verified.antt`), so this is wider than what it would state |
| A program can be proved to make only the outside calls it lists | What you will be able to prove: Bounded calls | T0 | None |
| A pool can be proved always able to cover what it owes | What you will be able to prove: Solvency | T0 | None |
| A program can be proved to have no way to pause, mint or change a fee | What you will be able to prove: No hidden controls | T0 | None |
| A launch can be proved to charge everyone in the same batch the same price | What you will be able to prove: Fair launch | T0 | None |
| A creator can be proved unable to sell faster than the published schedule | What you will be able to prove: Locked creator | T0 | None |
| Using an account after another program may have changed it, without reading it again, is to be a compile error | What you will be able to prove | T0 | None |
| A proof can't stop a price from falling or one person from using many wallets, and can't protect against a program whose owner can still replace its code | What you will be able to prove | T0 | None |
| The study of Rattle and of existing work on Solana is done | Roadmap, first item ticked | T0 | Partly: ADR-0001 to ADR-0003 cite the Rattle files that were read. No record here shows the study of other work on Solana |
| The design is done | Roadmap, second item ticked | T0 | None. The design is not finished: ADR-0001 to ADR-0003 are Proposed, ADR-0004 and ADR-0005 are open, and no seam document is written |
| Rattle is an unaudited research preview that says not to use it in production | FAQ: Can I use it for real money? | T0 | Rattle's root `README.md`: its opening lines and Security considerations |
| rattle-svm will inherit Rattle's status, and nothing built with it should hold real funds before an independent audit | FAQ: Can I use it for real money? | T0 | None |
| lean-svm compiles Lean 4 to Solana and works today | FAQ: How is this different from lean-svm? | T0 | None of ours. We have not run it |
| rattle-svm makes Solana part of its language's own proofs | FAQ: How is this different from lean-svm? | T0 | None. ADR-0001 (Proposed) states the design |
| Rattle proves much of the routine memory safety itself and leaves a list of goals | FAQ: Do I have to write proofs by hand? | T0 | `rattle/docs/GUIDE.md`: "leaves you a list of goals". On Solana, a store into data of an account passed writable that the program cannot change is the library's to prevent, not the proof's (ADR-0014, RQ-PLAT-031) |
| Rattle was designed with AI models helping to write proofs, and its checker doesn't care who wrote them | FAQ: Do I have to write proofs by hand? | T0 | Rattle's root `README.md`, opening, on smarter models that assist; `rattle/docs/THREAT_MODEL.md`, opening, on proofs whose author is careless |

The README's credits and its statement that the project is independent are statements of fact about people and
organizations, not about what software does, so they carry no tier.
| Solana is not a library on top of the language: accounts are the program's input and calls to other programs its system calls | The idea that makes it different | T0 | ADR-0001 (Proposed) and ADR-0005 (open) design it; nothing is built |
| rattle-svm is adding Solana as Rattle's second platform | The idea that makes it different | T0 | None. No platform model exists yet |
| The sketch's first clause limits every outside call to the two transfers it lists, and its second keeps the pool's product | What it will look like, the sketch's comments | T0 | None. The sketch is not code |
| The sketch is a design, not working code, and its syntax will change | What it will look like | T0 | True as stated: no compiler exists |
