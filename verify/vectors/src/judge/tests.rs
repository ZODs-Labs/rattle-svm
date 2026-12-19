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

/// The slow kernel's lines for each claim, as `antt-core --hashes --show` prints them, each resting on `axioms`.
fn kernel_lines(claims: &[&str], axioms: &str, last: &str) -> String {
    let shown: Vec<String> = claims
        .iter()
        .map(|claim| {
            format!(
                "-- content hash of \"Conformance.Case.Case\": 00\n-- content hash of the statement of \"{claim}\": \
                 00; 0 level parameters\n-- it rests on 40 other items; items that took an answer from native code: \
                 26; axioms: {axioms}\n\n"
            )
        })
        .collect();
    format!(
        "kernel: proved\nchecked: 9 items\n\n{}{last}",
        shown.concat()
    )
}

/// Verifies RQ-VER-062.
#[test]
fn passes_a_recheck_that_gives_each_claim_one_line_on_no_axiom() {
    let first = kernel_lines(
        &["Cases.Case_a_1.allowed", "Cases.Case_a_1.hashed"],
        "none",
        "passed\n",
    );
    let second = kernel_lines(&["Cases.Case_b_2.allowed"], "none", "passed\n");
    assert_eq!(judge_recheck(&plan_of_three(), &[first, second]), Ok(()));
}

/// Verifies RQ-VER-062.
#[test]
fn fails_a_claim_that_rests_on_an_axiom() {
    let lines = kernel_lines(
        &["Cases.Case_a_1.allowed", "Cases.Case_a_1.hashed"],
        "none",
        "passed\n",
    ) + &kernel_lines(&["Cases.Case_b_2.allowed"], "Prim.Axiom.lem", "passed\n");
    assert_eq!(
        judge_recheck(&plan_of_three(), &[lines]),
        Err(vec![Failure::RestOnAxioms(vec![
            "Cases.Case_b_2.allowed: Prim.Axiom.lem".to_owned()
        ])])
    );
}

/// Verifies RQ-VER-062.
#[test]
fn fails_a_claim_with_no_line_or_two_and_a_line_outside_the_plan() {
    let lines = kernel_lines(
        &[
            "Cases.Case_a_1.allowed",
            "Cases.Case_a_1.allowed",
            "Cases.Case_c_3.allowed",
        ],
        "none",
        "passed\n",
    );
    assert_eq!(
        judge_recheck(&plan_of_three(), &[lines]),
        Err(vec![Failure::ClaimLines {
            missing: vec![
                "Cases.Case_a_1.hashed".to_owned(),
                "Cases.Case_b_2.allowed".to_owned(),
            ],
            repeated: vec!["Cases.Case_a_1.allowed".to_owned()],
            unexpected: vec!["Cases.Case_c_3.allowed".to_owned()],
        }])
    );
}

/// Verifies RQ-VER-062.
#[test]
fn fails_a_call_that_does_not_end_with_passed() {
    let claims = [
        "Cases.Case_a_1.allowed",
        "Cases.Case_a_1.hashed",
        "Cases.Case_b_2.allowed",
    ];
    let refused = kernel_lines(
        &claims,
        "none",
        "Rattle.choice: no proof of Prim.Axiom.ac\n",
    );
    assert_eq!(
        judge_recheck(&plan_of_three(), &[refused]),
        Err(vec![Failure::NotPassed(1)])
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
        summary(texts, &plan).unwrap(),
        format!(
            "case modules: 2\ndeclarations admitted: 4\nclaims rechecked by the slow kernel, none resting on an \
             axiom: 1\nclaims not rechecked, in modules with a refused claim: 2\nclaims refused, as \
             verify/vectors/known-refusals lists: 1\nrefused Cases.Case_a_1 hashed: {MESSAGE}\n"
        )
    );
}
