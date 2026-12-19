use super::inputs::{NOT_IN_FULL, Refused};
use super::*;
use serde_json::{Value, json};

const DECLARATIONS: &str = "Case_a_1 3 allowed hashed\nCase_b_2 2 allowed\n";
const MESSAGE: &str = "computed as far as they go, the two types are `Path Bool false true`";

/// A module of the cases as `AnTT`'s report gives it: its counts, each of [`NOT_IN_FULL`] 0 but those in `odd`, and
/// its refused claims, each with its message.
fn module(name: &str, admitted: u64, refused: &[(&str, &str)], odd: &[(&str, u64)]) -> Value {
    let mut counts = json!({"admitted": admitted, "rejected": refused.len()});
    for count in NOT_IN_FULL {
        let value = odd
            .iter()
            .find(|(name, _)| *name == count)
            .map_or(0, |(_, value)| *value);
        counts[count] = json!(value);
    }
    let reports: Vec<Value> = refused
        .iter()
        .map(|(claim, message)| {
            json!({"name": claim, "status": "rejected", "errors": [{"message": message}]})
        })
        .collect();
    json!({"name": name, "library": "Cases", "counts": counts, "declaration_reports": reports, "stopped": null})
}

fn report_of(mut modules: Vec<Value>, no_modules: &Value, in_all: u64) -> String {
    modules.push(json!({"name": "std.Path", "library": "std", "counts": {}}));
    json!({
        "modules": modules,
        "libraries": [{"name": "Cases", "files_that_are_no_modules": no_modules}],
        "sums": {"files_that_are_no_modules": in_all},
    })
    .to_string()
}

fn agreeing(a_1: Value) -> String {
    report_of(
        vec![
            module("Cases", 0, &[], &[]),
            a_1,
            module("Cases.Case_b_2", 2, &[], &[]),
        ],
        &json!([]),
        0,
    )
}

fn judged(report: &str, known: &str) -> Result<Plan, Vec<Failure>> {
    judge_report(Texts {
        declarations: DECLARATIONS,
        report,
        known,
    })
}

fn digest_of(message: &str) -> String {
    Refused {
        claim: String::new(),
        message: message.to_owned(),
    }
    .digest()
}

/// Verifies RQ-VER-060.
#[test]
fn plans_every_claim_of_a_report_that_agrees() {
    let plan = judged(&agreeing(module("Cases.Case_a_1", 3, &[], &[])), "").unwrap();
    assert_eq!(
        plan,
        Plan {
            claims: vec![
                "Cases.Case_a_1.allowed".to_owned(),
                "Cases.Case_a_1.hashed".to_owned(),
                "Cases.Case_b_2.allowed".to_owned(),
            ],
            modules_in_part: vec![],
        }
    );
}

/// Verifies RQ-VER-060.
#[test]
fn fails_a_case_that_the_writer_drops_or_adds() {
    let dropped = report_of(
        vec![
            module("Cases", 0, &[], &[]),
            module("Cases.Case_a_1", 3, &[], &[]),
        ],
        &json!([]),
        0,
    );
    let failures = judged(&dropped, "").unwrap_err();
    assert_eq!(
        failures,
        [Failure::Modules {
            missing: vec!["Cases.Case_b_2".to_owned()],
            unexpected: vec![],
        }]
    );
    let added = report_of(
        vec![
            module("Cases.Case_a_1", 3, &[], &[]),
            module("Cases.Case_b_2", 2, &[], &[]),
            module("Cases.Case_c_3", 1, &[], &[]),
        ],
        &json!([]),
        0,
    );
    assert_eq!(
        judged(&added, "").unwrap_err(),
        [Failure::Modules {
            missing: vec!["Cases".to_owned()],
            unexpected: vec!["Cases.Case_c_3".to_owned()],
        }]
    );
}

/// Verifies RQ-VER-060.
#[test]
fn fails_a_claim_that_the_writer_drops() {
    let failures = judged(&agreeing(module("Cases.Case_a_1", 2, &[], &[])), "").unwrap_err();
    assert_eq!(
        failures,
        [Failure::Declarations {
            module: "Cases.Case_a_1".to_owned(),
            expected: 3,
            checked: 2,
        }]
    );
}

/// Verifies RQ-VER-060.
#[test]
fn fails_each_count_of_a_module_not_admitted_in_full() {
    for count in NOT_IN_FULL {
        let report = agreeing(module("Cases.Case_a_1", 3, &[], &[(count, 1)]));
        assert_eq!(
            judged(&report, "").unwrap_err(),
            [Failure::NotInFull {
                module: "Cases.Case_a_1".to_owned(),
                counts: vec![format!("{count} 1")],
            }],
            "{count}"
        );
    }
    let mut stopped = module("Cases.Case_a_1", 3, &[], &[]);
    stopped["stopped"] = json!({"why": "a limit"});
    let failures = judged(&agreeing(stopped), "").unwrap_err();
    assert_eq!(
        failures[0].to_string(),
        "Cases.Case_a_1 is not admitted in full: stopped early"
    );
}

/// Verifies RQ-VER-060.
#[test]
fn fails_files_that_are_no_module_with_antts_reasons() {
    let stray = json!([{"file": "src/Stray.antt", "why": "no mod line names it"}]);
    let report = report_of(
        vec![
            module("Cases", 0, &[], &[]),
            module("Cases.Case_a_1", 3, &[], &[]),
            module("Cases.Case_b_2", 2, &[], &[]),
        ],
        &stray,
        1,
    );
    assert_eq!(
        judged(&report, "").unwrap_err(),
        [Failure::NoModules(vec![
            "src/Stray.antt: no mod line names it".to_owned()
        ])]
    );
    let counted_only = report_of(vec![module("Cases", 0, &[], &[])], &json!([]), 2);
    let failures = judged(&counted_only, "").unwrap_err();
    assert!(failures.contains(&Failure::NoModules(vec!["2 in all".to_owned()])));
}

/// Verifies RQ-VER-060.
#[test]
fn holds_the_refused_claims_to_the_known_refusals() {
    let refusing = agreeing(module("Cases.Case_a_1", 2, &[("hashed", MESSAGE)], &[]));
    let listed = format!("a_1.fix hashed {} NC-007\n", digest_of(MESSAGE));
    let plan = judged(&refusing, &listed).unwrap();
    assert_eq!(plan.modules_in_part, ["Cases.Case_a_1"]);
    assert_eq!(plan.claims, ["Cases.Case_b_2.allowed"]);
    let unlisted = format!("a_1.fix hashed {}", digest_of(MESSAGE));
    assert_eq!(
        judged(&refusing, "").unwrap_err(),
        [Failure::Refusals {
            unlisted: vec![unlisted.clone()],
            unmet: vec![],
        }]
    );
    let other = format!("a_1.fix hashed {} NC-007\n", digest_of("other"));
    assert_eq!(
        judged(&refusing, &other).unwrap_err(),
        [Failure::Refusals {
            unlisted: vec![unlisted],
            unmet: vec![format!("a_1.fix hashed {}", digest_of("other"))],
        }]
    );
    let passing = agreeing(module("Cases.Case_a_1", 3, &[], &[]));
    assert!(matches!(
        judged(&passing, &listed).unwrap_err().as_slice(),
        [Failure::Refusals { unlisted, unmet }] if unlisted.is_empty() && unmet.len() == 1
    ));
}

/// Verifies RQ-VER-060.
#[test]
fn digests_a_message_by_sha_256() {
    assert_eq!(
        digest_of("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

/// Verifies RQ-VER-060.
#[test]
fn refuses_inputs_that_it_cannot_read() {
    let report = agreeing(module("Cases.Case_a_1", 3, &[], &[]));
    let digest = digest_of(MESSAGE);
    for known in [
        "a_1.fix hashed NC-7\n".to_owned(),
        format!("a_1 hashed {digest} NC-7\n"),
        format!("a_1.fix hashed {} NC-7\n", digest.to_uppercase()),
        format!("a_1.fix hashed {digest} 7\n"),
        format!("a-1.fix hashed {digest} NC-7\n"),
    ] {
        let failures = judged(&report, &known).unwrap_err();
        assert!(
            failures[0]
                .to_string()
                .starts_with("verify/vectors/known-refusals has the line "),
            "{known}"
        );
    }
    let failures = judge_report(Texts {
        declarations: "Case_a_1 three\n",
        report: &report,
        known: "",
    })
    .unwrap_err();
    assert!(failures[0].to_string().contains("not a module and a count"));
    let failures = judged("{", "").unwrap_err();
    assert!(
        failures[0]
            .to_string()
            .starts_with("AnTT's report is not JSON: ")
    );
    let failures = judged(r#"{"modules": [], "libraries": [], "sums": {}}"#, "").unwrap_err();
    assert_eq!(
        failures[0].to_string(),
        "AnTT's report names no library Cases"
    );
}

fn plan_of_three() -> Plan {
    judged(&agreeing(module("Cases.Case_a_1", 3, &[], &[])), "").unwrap()
}

/// A plan that leaves out `Cases.Case_a_1`, whose claim `hashed` is a known refusal.
fn plan_with_one_in_part() -> Plan {
    let refusing = agreeing(module("Cases.Case_a_1", 2, &[("hashed", MESSAGE)], &[]));
    judged(
        &refusing,
        &format!("a_1.fix hashed {} NC-007\n", digest_of(MESSAGE)),
    )
    .unwrap()
}

/// The modules of a cache of the report above: the root, the two case modules and one of a dependency.
const ALL_MODULES: [&str; 4] = ["Cases", "Cases.Case_a_1", "Cases.Case_b_2", "std.Path"];

/// The names in a rechecked cache's top folder: a checked file for each module, and the cache's own entries.
fn cache_of(modules: &[&str]) -> String {
    let files = modules.iter().map(|module| format!("{module}.oantt\n"));
    files
        .chain(["judged\n".to_owned(), "records\n".to_owned()])
        .collect()
}

/// What `antt-core --kernel proved` prints over a cache with `modules` module files, `unchecked` of them with
/// statements alone, with `last` as its last line.
fn kernel_output(modules: usize, unchecked: usize, last: &str) -> String {
    format!(
        "kernel: proved\n\"/cache\": {modules} modules checked; not checked: {unchecked} files with statements alone, \
         0 second files with the same items; not read: 1 other file, the folder \"/cache/records\"\nchecked: 158 \
         items\nnative extensions enabled: nat, char, string; items that took an answer from native code: 120\n{last}"
    )
}

fn rechecked(plan: &Plan, cache_files: &str, output: &str) -> Result<u64, Vec<Failure>> {
    let texts = Texts {
        declarations: DECLARATIONS,
        report: "",
        known: "",
    };
    judge_recheck(
        texts,
        plan,
        Recheck {
            cache_files,
            output,
        },
    )
}

/// Verifies RQ-VER-062.
#[test]
fn passes_a_recheck_that_checked_every_module_file_of_the_cache() {
    let output = kernel_output(4, 0, "passed\n");
    assert_eq!(
        rechecked(&plan_of_three(), &cache_of(&ALL_MODULES), &output),
        Ok(158)
    );
}

/// Verifies RQ-VER-062.
#[test]
fn fails_a_recheck_that_did_not_pass() {
    let output = kernel_output(
        4,
        0,
        "antt-core: an item rests on Prim.Axiom.lem, which no --allow-axioms names\n",
    );
    assert_eq!(
        rechecked(&plan_of_three(), &cache_of(&ALL_MODULES), &output),
        Err(vec![Failure::NotPassed])
    );
}

/// Verifies RQ-VER-062.
#[test]
fn fails_a_cache_that_lacks_a_covered_module_or_holds_one_in_part() {
    let cache = cache_of(&["Cases", "Cases.Case_a_1", "std.Path"]);
    let output = kernel_output(3, 0, "passed\n");
    assert_eq!(
        rechecked(&plan_with_one_in_part(), &cache, &output),
        Err(vec![Failure::CacheFiles {
            missing: vec!["Cases.Case_b_2".to_owned()],
            in_part: vec!["Cases.Case_a_1".to_owned()],
        }])
    );
}

/// Verifies RQ-VER-062.
#[test]
fn fails_a_recheck_that_checked_fewer_module_files_or_left_one_unchecked() {
    let cache = cache_of(&ALL_MODULES);
    for output in [
        kernel_output(3, 0, "passed\n"),
        kernel_output(4, 1, "passed\n"),
    ] {
        let line = output.lines().nth(1).map(str::to_owned);
        assert_eq!(
            rechecked(&plan_of_three(), &cache, &output),
            Err(vec![Failure::NotWhole { line, files: 4 }])
        );
    }
}

/// Verifies RQ-VER-062.
#[test]
fn fails_a_recheck_that_counts_no_items() {
    let output = kernel_output(4, 0, "passed\n").replace("checked: 158 items\n", "");
    assert_eq!(
        rechecked(&plan_of_three(), &cache_of(&ALL_MODULES), &output),
        Err(vec![Failure::NoItemCount])
    );
}

/// Verifies RQ-VER-060.
#[test]
fn sums_up_what_a_passing_run_checked() {
    let refusing = agreeing(module("Cases.Case_a_1", 2, &[("hashed", MESSAGE)], &[]));
    let listed = format!("a_1.fix hashed {} NC-007\n", digest_of(MESSAGE));
    let texts = Texts {
        declarations: DECLARATIONS,
        report: &refusing,
        known: &listed,
    };
    let plan = judge_report(texts).unwrap();
    assert_eq!(
        summary(texts, &plan, 158).unwrap(),
        format!(
            "case modules: 2\ndeclarations admitted: 4\nitems of the cache rechecked by the slow kernel, none \
             resting on an axiom: 158\nclaims among them: 1\nclaims not rechecked, in modules with a refused claim: \
             2\nclaims refused, as verify/vectors/known-refusals lists: 1\nrefused Cases.Case_a_1 hashed: {MESSAGE}\n"
        )
    );
}
