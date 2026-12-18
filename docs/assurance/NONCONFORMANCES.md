# Nonconformances

Each fault found in our work or our model: what it was, its cause, the check that should have caught it, the guard
added so that it cannot recur, and the requirements it touches. IDs run from `NC-001` and are never reused. A model
that disagrees with a real validator is recorded here.

| ID | Fault | Cause | Should have been caught by | Guard added | Requirement |
|---|---|---|---|---|---|
| NC-001 | `check-overflow-checks` passed a rustc command whose later flag turned overflow checks off: `-C overflow-checks=no`, `=false` or `overflow_checks=off` | It matched one spelling, not the rules by which rustc reads the option, where the last flag wins | A test for each spelling that rustc accepts | A parser by rustc's rules, with one test per spelling | RQ-VER-015 |
| NC-002 | The toolchain's tests passed with the overflow gate's call deleted from `build-antt` | The fake docker stopped at the image build, so no step after it ran in a test | A planted fault in `build-antt` | A recording fake docker, and a test of each step after the image | RQ-VER-011, RQ-VER-015 |
| NC-003 | Two clean builds of AnTT gave programs that differed in 24 bytes | mimalloc's build embeds `__DATE__` and `__TIME__` | The two-build comparison, which caught it | `SOURCE_DATE_EPOCH=0`; three clean builds of the final recipe are byte-identical | RQ-VER-043 |
| NC-004 | A trace named an ELF that did not run: a request could set a program's program data after it was deployed | Account lines were written past LiteSVM's program cache, which reloads only for an executable account | A test that sets a loader-owned state, or that compares the ELF hashed with the program cached | The runner refuses a state for a program, its program data or a sysvar, and refuses a run whose read-back ELF is not the cached program | RQ-VER-053 |
| NC-005 | `run-antt` ran a forged checker that accepts a false proof | The hash it checked, and the image it ran in, came from the folder it was checking | A test with a forged build folder whose own hash file matches | The checker's SHA-256 is pinned in the repository, the programs are copied before they are hashed, and they run in the base image named by digest | RQ-VER-055 |
| NC-006 | An AnTT project that allows an axiom proving everything passed every check | No tool read a project's axioms or native extensions, or an `axiom` declaration | A check of every project file and AnTT file in the tree | `check-proofs`, with the allowed entries listed in the repository by file | RQ-VER-048 |
| NC-007 | A Verifies line counted as evidence above an ignored test, and in a file that no build reaches | A citation was a line of text, with nothing asking whether its test runs | A test of a citation on a test that never runs | `check-trace` refuses both | RQ-VER-049 |
