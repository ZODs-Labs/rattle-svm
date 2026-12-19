# The rattle-svm engineering standard

Everyone who changes this repository, person or coding agent, reads this before the first edit. It is the law of
the repository. A rule here is changed only by an ADR that the owner has accepted. `docs/GLOSSARY.md` defines its
words.

## 1. What we are making, and what comes first

A compiler, a platform model and a library that let a Solana program be written in Rattle and proved.
When two goals conflict, the one higher in this list wins:

1. **True claims.** We never say more than the evidence shows.
2. **A small trusted base.** What must be believed without proof is short, readable and listed.
3. **Clarity.** A strong engineer who has never seen the project can follow any file in one sitting.
4. **Speed and size** of the output.
5. **Our own speed** of delivery.

**Assurance tiers.** Every public claim about what a program, a proof or the compiler guarantees names its tier.

| Tier | Meaning |
|---|---|
| T0 Sketch | Not run |
| T1 Tested | Runs, and agrees with an independent implementation on recorded inputs |
| T2 Proved to the model | The program's contract is proved against our model of Solana. The compiler is only tested |
| T3 Proved to the bytes | The proof reaches the bytes of the `.so`, trusting what `docs/assurance/TRUSTED.md` lists |

## 2. Architecture

`docs/ARCHITECTURE.md` shows the folders, the dependency table, the seven seams and the patterns we use. What it
states binds like this standard, and changes the same way: by an ADR that the owner has accepted.

### The shape

Ports and adapters around a pure pipeline. **Solana is a platform behind Rattle's existing port** (target,
loader, system-call table), as Linux already is. Nothing Solana-specific leaks into the pipeline, and
nothing about the pipeline leaks into the model of Solana.

### The dependency rule

Imports follow the table under "The dependency rule" in `docs/ARCHITECTURE.md`, and nothing else. `tools/check-layers`
enforces it, and a new folder is refused until it has a row there.

`verify/` shares no code with what it judges. It decodes instructions with Solana's own VM crate, never with
our table. A test that reuses the code under test proves nothing.

### The seams

Seven interfaces let lanes work in parallel. Each is a written document with examples, in `docs/seams/`, before code
depends on it. Once frozen, it changes only by ADR, and every lane that uses it is told first.

### Patterns

`docs/ARCHITECTURE.md` lists the patterns we use, and where.

**Not used:** global mutable state, singletons, service locators, inheritance-style trait towers, stringly
typed data, macros that hide control flow, a `utils` or `common` folder, a config flag for a decision we
can make, an abstraction with one user, and code kept "for later".

## 3. Reuse

Reuse makes a codebase smaller and its fixes land once. Duplication splits one truth into two that drift apart.

1. **Look before you write.** Before writing a function, type, lemma or test helper, search this repository and the
   pinned Rattle for one that does the job. If you write something close to what exists, say why in the hand-in.
2. **Prefer, in this order:** what Rattle or Rust's standard library provides; what this repository has; a small new
   piece; a new dependency, which needs an ADR.
3. **The second user lifts it.** With one user, code stays beside it. When a second user appears, move the code in a
   commit of its own to the lowest layer both may import, and name it for the domain. Never copy and edit.
4. **Where shared code lives:**

   | Shared by | Goes in |
   |---|---|
   | Both backends | A module of `compiler/` below both, named for its job, such as `compiler/frames` |
   | Programs | `library/svm` |
   | Proofs | `theory/`, when it is general. A lemma for one proof stays with that proof |
   | Rust crates in `verify/` | One crate in `verify/`, named for its job |
   | Checks in `tools/` | One crate in `tools/` |

   Nothing is shared between `verify/` or `tools/` and the rest. That separation is the point.
5. **Duplicate on purpose only across a trust boundary.** Two independent implementations, such as the two backends
   or our encoder and the decoder in Solana's VM crate, share a seam and nothing below it. Say so in one line at the
   top of the module. Anywhere else, two copies of the same logic is a defect.
6. **One fact, one place.** An opcode, a system call's hash, an account offset or a limit is defined once, as data,
   with its source. Everything else reads it.
7. **Reuse Rattle by import, then by patch, never by copy.** If Rattle must change, write a numbered patch. Copying a
   Rattle file into our tree needs an ADR, keeps its licence header, and makes the file ours to maintain.
8. **Generality is earned.** A shared piece has one job, no option without a user, and tests of its own. Write for
   the second user you have, never the third you imagine.

## 4. Clean code

Code is read far more than it is written. Write for a careful reader who is new to the project and short of time.

### Names

- **One word for one thing,** in every language and document. `docs/GLOSSARY.md` lists the project's words, and a
  new word is added there before it is used.
- **Functions are verbs** (`encode_instruction`), types and values are nouns (`Frame`), booleans are questions
  (`is_writable`).
- **Units belong in names or types:** `lamports`, `bytes`, `slot`. Never `amount`, `data`, `info`, `tmp`, `value2`,
  `manager`, `handler`, `helper`, `util` or `misc`.
- **No abbreviations** beyond those in the glossary.
- **Length follows reach:** a three-line loop may say `i`, a public item gets its full name.

### Functions

- **One level of abstraction.** A function either directs other functions or does one computation, not both.
- **Four parameters at most.** More become a struct named for what it is.
- **No flag parameters.** A `bool` or mode that switches behaviour is two functions or an enum.
- **No output parameters.** Return values.
- **Shallow:** return early on errors, and nest at most three levels deep.
- **Effects are visible.** A pure function does no I/O, logging or allocation it doesn't need. A function with effects
  says so in its name or type.
- **No surprises.** A getter doesn't allocate, log or call out. A check doesn't change state.

### Types and data

- **A type for every quantity and id:** `Lamports`, `Slot`, `Pubkey`, `Offset`. No bare integer crosses a module
  boundary.
- **Enums for closed sets,** matched in full. No catch-all arm on our own enums, so adding a case finds every use.
- **Constructors check, fields stay private** when the type has an invariant.
- **Immutable by default.** Mutation is local and visible.
- **No magic numbers.** Every constant is named, with its unit and source.
- **No tuples, maps or strings standing in for a type** across a module boundary.

### Errors

- **One error enum per module boundary.** Each variant says what happened and what the caller can do.
- **Errors carry context:** which input, which offset, which account.
- **Never swallow one.** No ignored results, no "log and carry on".
- **Panics only in tests.** On chain, every way to abort is named, and the contract allows it.

### State and flow

- **No global or static mutable state.** A function receives what it needs.
- **Data flows one way** through the pipeline. No pass reaches back into an earlier one.
- **No trait, callback or generic parameter** for something with one implementation. The ports and strategies named
  in `docs/ARCHITECTURE.md` are the exception: each has a second implementation planned.
- **One thread** in the compiler and the tools, unless a measurement shows the need.

### Modules and files

- **A module owns one noun,** and its public surface fits on one screen.
- **Read top to bottom:** public items first, then the private parts they use, in that order.
- **Tests sit beside the code** they test: Rust unit tests in a `tests` submodule next to it, and tests across modules
  in `tests/`. The file-length limit counts code without its tests.
- **A folder of more than twelve files** is split by concept.

### Per language

- **Which language:** Rattle for every program, the library and the compiler's own code; AnTT for models,
  specs and proofs; Rust only for `verify/` and `tools/`, which run on the host and judge the rest (ADR-0019). MIR
  written by hand only where Rattle's compiler can't yet build the code, with the reason beside it.
- **Rust:** forbid `unsafe_code`, deny all warnings and `clippy::pedantic`, require docs on public items, and use
  `#[must_use]` on results that matter. Keep the toolchain and every lint level in the repository.
- **Rattle:** plain `.rt` files for anything with a contract, `.rs` only for code with none. A contract is code: state
  it in `requires`, `ensures` and invariants, never in prose.
- **AnTT:** one concept per file, imports listed by name, `abbrev` only where a proof must see inside, and lemmas named
  for what they state, such as `swap_keeps_product`.

## 5. Comments

Good code explains itself. A comment is the exception, and a project full of comments is usually hiding unclear code.

**Write a comment only for:**

- **Why,** when the code can't show it: a validator's quirk, a limit, an order that matters. Name its public source.
- **The safety argument** above each `unsafe` block. The proof covers it too.
- **A doc comment on a public item:** one sentence on what it is for, then what a caller must know (errors, units,
  limits). Never repeat a contract in prose.

**Never put in a comment:**

- what the next line does
- ticket, milestone, plan, review, finding or nonconformance numbers
- requirement IDs in product code. They go in a one-line doc comment on the test or proof that verifies them, and in
  commit trailers. `TRACE.md` is built from those two places
- names of people or agents, dates, or history such as "was", "previously", "now" and "new"
- `TODO`, `FIXME`, `XXX` or `HACK`. Record a nonconformance instead
- commented-out code
- local paths, or anything from private notes
- jokes, emphasis or apologies

**References a comment may make:** an ADR in this repository, a Solana SIMD number, a section of a published
specification or paper, or a Rattle file at the pinned commit. Nothing else, since a reader must be able to follow it.

**Length:** one to three lines. Longer belongs in an ADR or in `docs/`, and the comment names it.

`tools/check-comments` refuses what a machine can see: a ticket ID (a milestone number, a dash and a ticket number)
anywhere, a requirement ID such as `RQ-PLAT-001` outside tests and proofs, the four markers above, dates, local paths,
commented-out code and comments longer than three lines. A checker reads for the rest of this section by hand, and
treats any comment that restates the code as a finding.

## 6. Ten rules for code

Adapted from Gerard Holzmann's *The Power of Ten* (JPL, 2006), which was written for C. Where we differ, the
difference is stated.

1. **Simple control flow.** No recursion in code that runs on chain. In AnTT, recursion is structural or has a
   measure, since a proof assistant has no other loop.
2. **Every loop has a bound** that is visible in the source or given as a measure in the proof.
3. **No heap on chain** unless a program opts in through one named allocator. Tools may allocate, but refuse
   input over a stated size.
4. **Short functions.** 60 lines at most, one job, cyclomatic complexity 10 or less. 15 is the ceiling, and
   only with a recorded deviation. A file is 400 lines at most, except tables and proofs.
5. **State what must hold.** In Rattle, `requires`, `ensures` and invariants. In Rust, a type where one can say it,
   and a checked error where none can. Holzmann asks for two assertions per function. We ask that nothing a
   function relies on goes unstated.
6. **Smallest scope.** Nothing is `pub` without a user outside its module.
7. **Every result is handled, and every input is checked** at the edge where it enters. No `unwrap`, `expect`,
   `panic!` or `todo!` in Rust outside tests. An error says what happened, where, and what to do.
8. **Generation and macros** only for tables. The generator is in the repository, and a check proves the file
   is fresh.
9. **Pointers are confined.** In Rattle, `unsafe` only in `library/svm/src/raw`. In Rust, `unsafe` is
   forbidden by the compiler.
10. **Zero warnings from day one,** at the strictest setting, in every language.

And two of our own:

11. **Integers are exact.** No silent wrap, no float anywhere near money, rounding direction named in the
    function's name and its contract.
12. **Deterministic output.** The same inputs give the same bytes. No time, path, locale, hash order or thread
    order in an output.

## 7. World-class practice

The rules above prevent bad code. These are what make it excellent.

### Interfaces

- **Easy to use right, hard to use wrong.** Types make invalid calls impossible, so they never need checking later.
- **Small.** Every public item has a user and a test. If it has neither, delete it.
- **Errors, limits and costs are part of the interface,** and its documentation states them.
- **Stable once frozen.** A seam changes only by ADR.

### Tests

- **Test behaviour through the public surface,** never private details, so a refactor doesn't break tests.
- **One behaviour per test, named as a sentence:** `rejects_an_account_owned_by_another_program`. Each reads as given,
  when, then.
- **Deterministic:** a fixed seed, no clock, no network, no dependence on order.
- **Properties for every pure transformation:** encode then decode gives the input back, and our arithmetic agrees with
  a big-integer library.
- **Golden files** for byte outputs such as ELF files and traces. They change only on purpose, in a commit that says why.
- **Mutation:** a suite that misses a planted fault isn't finished.
- **Fast:** unit tests run in seconds. A slow test is marked, and runs at landing.
- **Test code meets this standard too,** except that it may panic.

### Performance

- **Correct first, then measure, then change.** An optimisation commit shows the measurement before and after.
- **Track compute units and code size** for every example program. A regression is a finding.
- **State the cost** of anything that grows with its input. No accidental quadratic.

### Consistency

- **One way to do each thing.** A second way needs an ADR.
- **The formatter decides layout:** rustfmt, Rattle's formatter, `antt fmt`. Nobody argues about it.
- **A function is understood without opening another file,** or it is badly named or badly split.

### Change

- **Leave code better than you found it,** in a commit separate from your change.
- **Refactor with the tests green before and after,** and never change behaviour in the same commit.
- **Delete freely.** The history keeps it.

### The spaghetti test

A checker asks these of every change. Any "no" is a finding.

1. Can I name, in one noun, what each touched module owns?
2. Does data flow one way?
3. Is all state created, changed and read close together?
4. Are all functions within the size, nesting and parameter limits, with no flag arguments?
5. Is every piece of logic in one place only?
6. Does every comment say why, and nothing else?

## 8. Proofs

- **The statement comes first and is reviewed first.** It is written beside one plain sentence that says the
  same thing. If the two differ, the statement is wrong.
- **No axioms and no holes** in anything we claim. `sorry`-like gaps live only on a branch marked `open`.
- **Never weaken a statement to get a pass.** Report the open goal instead.
- **Every guarantee has a witness:** one concrete run that meets all its assumptions.
- **Every guarantee has broken twins:** edited copies of the program that must fail to prove, each for its own
  reason, and a harmless edit in the same place that must still pass.
- **A model is tested against reality.** Everything a real validator does must be allowed by our model. Where it
  is too loose or too strict, that is a nonconformance, not a footnote.
- **Trusted files** are listed in `docs/assurance/TRUSTED.md` with the reason each is believed.
  From milestone 1, `tools/check-trusted` fails if a claim rests on a file that is not listed.
- **Release verdicts** are built with no cache and rechecked with AnTT alone.

## 9. Requirements, hazards and traceability

Our practice follows these NASA documents, tailored by us: NPR 7150.2D (software engineering requirements) and
NASA-STD-8739.8B (software assurance and safety).

**We never write "NASA compliant", "NASA approved" or "flight ready".** Compliance is for NASA to judge. We
write "follows practices from NPR 7150.2D, tailored in docs/assurance/TAILORING.md".

| File in `docs/assurance/` | Holds |
|---|---|
| `REQUIREMENTS.md` | One testable sentence each, with "shall", an ID, a parent, a hazard, a tier and a verification method |
| `HAZARDS.md` | What could harm a user, its cause and its control. The requirements that verify each control are traced |
| `TRACE.md` | Generated from `REQUIREMENTS.md`, `HAZARDS.md`, the doc lines of tests and proofs, and commit trailers. Requirement to hazard, design, code, verification and nonconformance, both ways |
| `TRUSTED.md` | What is believed without proof |
| `CLAIMS.md` | Every public claim, its tier and its evidence |
| `DEVIATIONS.md` | Each rule we did not follow, why, who accepted it, and until when |
| `NONCONFORMANCES.md` | Each fault found: cause, where it should have been caught, and the guard added |
| `TAILORING.md` | Each NASA requirement we use: met, tailored (how), or not applicable (why) |

Use these, with their numbers, as the spine of `TAILORING.md`: SWE-052 traceability, SWE-057 architecture,
SWE-061 coding standard, SWE-066 and SWE-068 testing and its evaluation, SWE-087 peer review, SWE-134 safety
design, SWE-135 static analysis, SWE-211 testing reused parts as our own, SWE-219 MC/DC coverage, SWE-220
complexity of 15 or lower.

- **Verification methods:** Proof, Test, Analysis, Inspection. Each requirement names one or more.
- **Coverage.** For the safety-critical Rust and for the compiler's decisions, the target is MC/DC: a table in the
  test shows each condition changing the outcome on its own. Where a proof stands in for coverage, or no tool
  measures it, that is a recorded deviation, not a silence.
- **Independence.** A checker never wrote what it checks. Say plainly that this is peer review. It is not
  independent verification and validation in NASA's sense, which needs people outside the project.

**Hazards to start from:**

| ID | Hazard |
|---|---|
| HZ-1 | Compiled code does something its source does not, and funds move |
| HZ-2 | A guarantee is true of our model and false of Solana |
| HZ-3 | A guarantee is true only because its assumptions can never hold |
| HZ-4 | The deployed bytes are not the bytes that were proved |
| HZ-5 | The proof checker accepts a false proof |
| HZ-6 | A reader understands a guarantee to say more than it does |
| HZ-7 | A dependency or a build step is changed by someone else |

`docs/assurance/HAZARDS.md` repeats each of these sentences, word for word, beside its cause and its control. They
change only by an ADR that the owner has accepted.

**ID forms.** An ID is never reused or renumbered.

| Form | Names |
|---|---|
| `RQ-PLAT-001` | A requirement on the model of Solana as a Rattle platform, in `spec/` and `theory/`, or on the programs proved on it, in `programs/` |
| `RQ-COMP-001` | A requirement on the compiler, in `compiler/` |
| `RQ-LIB-001` | A requirement on the svm library, in `library/svm/` |
| `RQ-VER-001` | A requirement on what verifies: `verify/`, `tools/` and the proof toolchain in `toolchain/` |
| `HZ-1` | A hazard, numbered from 1 |
| `DEV-001` | A deviation |
| `NC-001` | A nonconformance |
| `ADR-0001` | A decision record, in `docs/adr/0001-<title>.md` |

A requirement's number has three digits, from `001`. A requirement is never deleted: one that no longer applies
starts its sentence with `Withdrawn:` and keeps its ID.

## 10. Configuration and supply chain

- Rattle is pinned to one commit in `toolchain/rattle.rev`. Our changes to it are numbered patches, one concern
  each, with a reason at the top. The patch set stays small, and its size is reported at each review.
- Every tool, container image, crate and data set is pinned by exact version and hash. Lock files are committed.
- **Latest releases.** Each of them is pinned at its latest stable release, and moves when a new one comes out. A
  part with no releases, such as Rattle, is pinned at the latest commit of its main branch. Alphas, betas and release
  candidates don't count. A pin held at an older release says why in a comment beside it, such as another dependency
  that requires the older one, and moves once that reason is gone. The benchmark's entrants are the one exception:
  they build as their authors pin them, since that build is the one their published figures come from (ADR-0018).
- Two clean builds give the same bytes. From milestone 2 the second build runs on another machine.
- A new dependency needs an ADR: what it does, who maintains it, its licence, its size, and what we would do
  without it.
- **Licences.** Never copy code or data whose licence is missing or does not allow it. `asymmetric-research/lean-svm`
  is AGPL-3.0: compare results with it, never copy from it. The `firedancer-io/test-vectors` repository shows no
  licence: fetch it at a pinned commit, never add it to ours. Credit Rattle and lean-svm wherever their ideas or
  code are used, and keep their notices.

## 11. Commits

The history is part of the product. A reviewer reads it from the first commit to the last and understands how the
system was built.

- **One idea per commit.** If the subject needs "and", split it.
- **Every commit stands on its own.** It builds, its layer's checks pass, and `git bisect` works at every point.
- **Aim for under 200 changed lines,** counting added and deleted. Generated files, lock files and long proofs may
  go over, in a commit of their own. `tools/check-commits` warns above 200.
- **Never mix** a move or a rename with a change, formatting with a change, or generated output with hand-written
  code.
- **Order within a piece of work:** decision (ADR) -> requirement -> statement or interface -> implementation
  with its tests -> proof -> documentation. A bug fix commits its failing test with the fix, and the message
  quotes how it failed before.
- **Linear history.** Rebase, then fast-forward only. No merge commits, and never rewrite what has landed. A fix
  asked for by a check is folded into the commit it belongs to, before landing.
- **`wip:` parks unfinished work on a branch.** It never lands, and neither does a `fixup!` or `squash!` commit.

```
feat(select): emit the high half of a 64-bit multiply

sBPF v3 has no instruction for it, so build it from four 32-bit products.
Checked against a big-integer library on edge values and 10,000 random pairs.
Considered calling a runtime routine: 2 more instructions at each use.

Req: RQ-COMP-014
Verified: verify/cases/mul_high.jsonl
```

These rules hold for every commit after `83d1e2e`, the commit that added the README:

- **Subject:** `type(scope): what is now true`, in the imperative, 72 characters at most, no full stop.
- **Types:** `spec`, `theory`, `feat`, `fix`, `proof`, `test`, `docs`, `build`, `refactor`, `perf`, `chore`.
- **Scope:** lowercase letters, digits and `-`. Ignoring case, it equals a folder name, or a file name without its
  extension, of some file that the commit changes, such as `solana`, `machine`, `words`, `select`, `svm`, `verify`.
- **Body:** required, one blank line below the subject, at least one sentence. Why, what else was considered, and
  what is still missing. Never a list of what the diff already shows. Trailers alone are not a body.
- **Trailers:** the last paragraph, one `Key: value` line per key, with only these keys: `Req`, `Hazard`,
  `Verified`, `ADR`, `Deviation`. Values are IDs separated by `, `, except `Verified`, which is one or more paths,
  separated by `, `, that exist in the commit's tree. No other trailer, such as `Co-Authored-By` or `Signed-off-by`.
- **Branches:** `m1/loader-statics`. Each milestone ends with an annotated tag, `m1`, whose message is its review's
  summary.

## 12. Done means

A piece of work is done when all of these are true, and not before:

1. Its requirement exists, and its rows for `docs/assurance/` are written. The Tech Lead adds them and regenerates
   `TRACE.md` as the branch's last commit.
2. It meets every section from Architecture to Proofs, or has an accepted deviation.
3. Its test was seen to fail without the change, and passes with it.
4. Its layer's checks pass from a clean state, with zero warnings.
5. A checker who did not write it has passed it.
6. The documents that describe it are true again, in the same branch.
7. Its tier is stated, and nothing about it claims more.

## 13. Writing

Plain English, short sentences, defined terms. A document says what is true now, not what changed. Numbers have a
source. No praise words for our own work: no "blazing", "bulletproof", "world class" or "military grade". Let the
evidence do that.

## 14. Public and private

The repository is public. Never commit private notes, local paths, machine names, keys, tokens or anyone's personal
details, and never put them in a commit message. Files whose names end in `.local.md` hold notes for one machine and
stay untracked.

## 15. How the rules are checked

`docs/COMMANDS.md` says how to run each check. A run that skips a check does not pass.

| Rule | Section | Checked by |
|---|---|---|
| Every tracked file lies in a folder that has a row in the dependency table | 2 | `tools/check-layers`, RQ-VER-002 |
| A Rust package's path dependencies, workspace members and patches lie in folders that its folder may import | 2 | `tools/check-layers`, RQ-VER-003 |
| An AnTT file imports only what its project's mounts allow. Files whose imports can't be read yet are refused | 2 | `tools/check-layers`, RQ-VER-004 |
| `TRACE.md` is generated, never typed | 9 | `tools/check-trace`, RQ-VER-005 |
| Requirement rows keep their form, IDs are unique, parents form no cycle, and every cited ID exists | 9 | `tools/check-trace`, RQ-VER-006 |
| A `Verifies` line counts only on a test that runs: not marked `#[ignore]`, and in a file that a `mod` of its crate reaches | 9 | `tools/check-trace`, RQ-VER-049 |
| No axiom, hole or native extension in our AnTT files and project files unless `tools/allowed-axioms.txt` or `tools/allowed-native-extensions.txt` allows it for that file | 8 | `tools/check-proofs`, RQ-VER-048 |
| Every tracked file in `spec/` is named, by its path or a folder below `spec/` that holds it, in the What or Version cell of a row of `docs/assurance/TRUSTED.md`; `spec/` alone names none. Every path written as the first word of a code span in a row, less a leading `./`, is tracked, the pins in Version cells among them. A path in plain text, after another word in a code span, or outside the rows is not read | 8 | `tools/check-trusted`, RQ-VER-058 |
| Every external part that a claim rests on, such as AnTT or Rattle, has a row in `TRUSTED.md`, and each pin still holds the version that its row states. `tools/check-trusted` reads the parts from the rows, not from the proofs, so it cannot see a part that a proof uses and no row names, and it does not read what a pin holds | 8 | By hand: a checker |
| Every pin a change adds or moves is at its latest stable release, or a comment beside it says why not | 10 | By hand: a checker |
| Commit messages keep their form, with no merge, `wip:`, `fixup!` or `squash!` commit | 11 | `tools/check-commits`, RQ-VER-007 |
| In comments: no requirement ID outside tests and proofs, no `TODO`, `FIXME`, `XXX` or `HACK`, no date, local path or commented-out code, and no comment longer than three lines. In any tracked text file: no ticket ID | 5 | `tools/check-comments`, RQ-VER-008 |
| In comments: nothing that says what the next line does; no milestone, plan, review, finding or nonconformance number; no name of a person or agent, and no history; nothing from private notes; no joke, emphasis or apology; and only the references that section 5 allows | 5 | By hand: a checker |
| No private word in a tracked file's path or content, or in a commit's message or identity, and no tracked `*.local.md` | 14 | `tools/check-private`, RQ-VER-009 |
| Every check runs, and the run says which ran, passed, failed or were skipped | 15 | `tools/check-all`, RQ-VER-010 |
| Rust: `unsafe` forbidden, no warnings, `clippy::pedantic`, docs on public items, at most 60 lines and four parameters to a function | 4, 6 | The compiler and clippy, at the lint levels each Rust workspace keeps, RQ-VER-026 |
| Every other rule | All | By hand: a checker reads each change against this standard, with the spaghetti test of section 7 |

Some rules that a machine could check have no check yet: the limits on the length of a file and the size of a folder
(RQ-VER-027); the limits on functions beyond what clippy measures; the ban on `unwrap`, `expect`, `panic!` and
`todo!` outside tests, which clippy's lints could enforce; layout by rustfmt, for which `cargo fmt --check` is run by
hand today; the word-for-word copy of HZ-1 to HZ-7 in `docs/assurance/HAZARDS.md`; and where `unsafe` may appear in
Rattle. A checker reads for each of them by hand until a check does. RQ-VER-001 requires this standard to say which
rules are checked by hand, which this section does, and every rule that a machine can check to be checked by one.
