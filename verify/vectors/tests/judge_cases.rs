//! Runs `judge-cases` as `check-vectors` does, and checks what it prints and how it exits.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const JUDGE_CASES: &str = env!("CARGO_BIN_EXE_judge-cases");
const DECLARATIONS: &str = "Case_a_1 2 allowed\n";
const REPORT: &str = r#"{"modules": [
  {"name": "Cases", "library": "Cases", "declaration_reports": [], "stopped": null, "counts": {"admitted": 0,
   "rejected": 0, "with_holes": 0, "axioms": 0, "undetermined": 0, "errors_outside": 0, "admitted_by_signature": 0}},
  {"name": "Cases.Case_a_1", "library": "Cases", "declaration_reports": [], "stopped": null, "counts": {"admitted": 2,
   "rejected": 0, "with_holes": 0, "axioms": 0, "undetermined": 0, "errors_outside": 0, "admitted_by_signature": 0}}],
 "libraries": [{"name": "Cases", "files_that_are_no_modules": []}], "sums": {"files_that_are_no_modules": 0}}"#;
const KERNEL: &str = "kernel: proved\n-- content hash of the statement of \"Cases.Case_a_1.allowed\": 00; 0 level \
                      parameters\n-- it rests on 3 other items; items that took an answer from native code: 1; \
                      axioms: none\npassed\n";

/// A folder of the texts that `check-vectors` keeps, removed when the test ends.
struct Texts(PathBuf);

impl Texts {
    fn new(test: &str, report: &str) -> io::Result<Self> {
        let folder =
            std::env::temp_dir().join(format!("judge-cases-{test}-{}", std::process::id()));
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("declarations"), DECLARATIONS)?;
        fs::write(folder.join("report.json"), report)?;
        fs::write(folder.join("known-refusals"), "")?;
        fs::write(folder.join("recheck-1"), KERNEL)?;
        Ok(Self(folder))
    }

    fn judge(&self, mode: &str, outputs: &[&str]) -> io::Result<Output> {
        let path = |name: &str| self.0.join(name);
        Command::new(JUDGE_CASES)
            .arg(mode)
            .args([
                path("declarations"),
                path("report.json"),
                path("known-refusals"),
            ])
            .args(outputs.iter().map(|name| self.0.join(name)))
            .output()
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Texts {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("cannot remove {}: {error}", self.0.display());
        }
    }
}

/// Verifies RQ-VER-060.
#[test]
fn prints_the_plan_of_the_recheck_for_a_report_that_holds() {
    let texts = Texts::new("plan", REPORT).unwrap();
    let output = texts.judge("report", &[]).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "claim Cases.Case_a_1.allowed\n"
    );
}

/// Verifies RQ-VER-060, RQ-VER-062.
#[test]
fn prints_what_a_passing_run_checked() {
    let texts = Texts::new("passing", REPORT).unwrap();
    let output = texts.judge("recheck", &["recheck-1"]).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(
        printed.starts_with("case modules: 1\ndeclarations admitted: 2\n"),
        "{printed}"
    );
}

/// Verifies RQ-VER-060, RQ-VER-062.
#[test]
fn fails_the_run_with_each_reason_and_status_1() {
    let texts = Texts::new(
        "failing",
        &REPORT.replace("\"admitted\": 2", "\"admitted\": 1"),
    )
    .unwrap();
    let output = texts.judge("report", &[]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "judge-cases: the run fails:\nCases.Case_a_1 admits or refuses 1 declarations; seam S7 fixes 2 for it\n"
    );
    let fixed = Texts::new("axiom", REPORT).unwrap();
    fs::write(
        fixed.path().join("recheck-1"),
        KERNEL.replace("axioms: none", "axioms: Prim.Axiom.ac"),
    )
    .unwrap();
    let output = fixed.judge("recheck", &["recheck-1"]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8(output.stderr).unwrap().contains(
        "claims rest on axioms, by the slow kernel's lines: Cases.Case_a_1.allowed: Prim.Axiom.ac"
    ));
}

/// Verifies RQ-VER-060.
#[test]
fn refuses_a_call_of_another_shape() {
    let texts = Texts::new("usage", REPORT).unwrap();
    let output = texts.judge("other", &[]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("judge-cases: usage: judge-cases report ")
    );
    let missing = Command::new(JUDGE_CASES)
        .args(["report", "absent"])
        .output()
        .unwrap();
    assert!(
        String::from_utf8(missing.stderr)
            .unwrap()
            .starts_with("judge-cases: cannot read absent: ")
    );
}
