//! The check run as a program: what it does with the list that the environment names.

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Output};

use check::git::CommitId;
use check::sandbox::ThrowawayRepository;

/// A list file outside the repository, removed when dropped.
struct ListFile(PathBuf);

impl ListFile {
    fn create(name: &str, text: &str) -> io::Result<Self> {
        let path = env::temp_dir().join(format!(
            "rattle-svm-tools-{}-{name}.txt",
            std::process::id()
        ));
        fs::write(&path, text)?;
        Ok(Self(path))
    }
}

impl Drop for ListFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn repository(name: &str) -> io::Result<ThrowawayRepository> {
    let sandbox = ThrowawayRepository::create(name)?;
    sandbox.write("docs/a.md", "a line that names zorblat\n")?;
    sandbox.commit("first\n\nA body.\n")?;
    Ok(sandbox)
}

fn run(sandbox: &ThrowawayRepository, list: Option<&std::path::Path>) -> io::Result<Output> {
    check_private(sandbox, list).output()
}

fn check_private(sandbox: &ThrowawayRepository, list: Option<&std::path::Path>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_check-private"));
    command
        .current_dir(sandbox.root())
        .env_remove("RATTLE_SVM_PRIVATE_WORDS");
    if let Some(path) = list {
        command.env("RATTLE_SVM_PRIVATE_WORDS", path);
    }
    command
}

/// A repository whose last commit names zorblat in its body, and whose files name no word.
fn repository_with_a_word_in_a_body(name: &str) -> io::Result<(ThrowawayRepository, CommitId)> {
    let sandbox = ThrowawayRepository::create(name)?;
    sandbox.write("docs/a.md", "plain\n")?;
    sandbox.commit("first\n\nA body.\n")?;
    sandbox.write("docs/b.md", "plain\n")?;
    let stored = sandbox.commit("second\n\nReviewed by zorblat.\n")?;
    Ok((sandbox, stored))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Verifies RQ-VER-009.
#[test]
fn reports_skipped_with_exit_3_when_the_variable_is_not_set() {
    let sandbox = repository("cli-unset").unwrap();
    let output = run(&sandbox, None).unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(
        text(&output.stdout),
        "check-private: SKIPPED: RATTLE_SVM_PRIVATE_WORDS is not set; set it to the private-word list to run this check.\n"
    );
}

/// Verifies RQ-VER-009.
#[test]
fn cannot_run_on_a_list_it_cannot_read() {
    let sandbox = repository("cli-missing").unwrap();
    let missing = env::temp_dir().join("rattle-svm-tools-no-such-list.txt");
    let output = run(&sandbox, Some(&missing)).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).starts_with(
        "check-private: cannot run: the private-word list that RATTLE_SVM_PRIVATE_WORDS names cannot be read:"
    ));
    assert_eq!(
        run(&sandbox, Some(std::path::Path::new("")))
            .unwrap()
            .status
            .code(),
        Some(2)
    );
}

/// Verifies RQ-VER-009.
#[test]
fn cannot_run_on_a_list_with_no_word() {
    let sandbox = repository("cli-empty").unwrap();
    let list = ListFile::create("empty", "# nothing\n\n").unwrap();
    let output = run(&sandbox, Some(&list.0)).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("holds no word, only comments and blank lines"));
}

/// Verifies RQ-VER-009.
#[test]
fn cannot_run_on_a_list_that_is_not_utf8() {
    let sandbox = repository("cli-bytes").unwrap();
    let list = ListFile::create("bytes", "").unwrap();
    fs::write(&list.0, b"\xff\xfe zorblat\n").unwrap();
    let output = run(&sandbox, Some(&list.0)).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("is not UTF-8"));
}

/// Verifies RQ-VER-009.
#[test]
fn cannot_run_on_a_list_inside_the_repository() {
    let sandbox = repository("cli-inside").unwrap();
    sandbox.write("private/list.txt", "zorblat\n").unwrap();
    let output = run(&sandbox, Some(&sandbox.root().join("private/list.txt"))).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("lies inside the repository"));
}

/// Verifies RQ-VER-009, RQ-VER-045.
#[test]
fn fails_on_a_word_in_a_tracked_file_without_printing_the_word() {
    let sandbox = repository("cli-found").unwrap();
    let list = ListFile::create("found", "# invented\nZORBLAT\n").unwrap();
    let output = run(&sandbox, Some(&list.0)).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(&output.stdout),
        "docs/a.md:1: check-private: the line holds word 2 of the private-word list. Remove the word; nothing on the list may be published.\n"
    );
    assert!(!text(&output.stdout).to_lowercase().contains("zorblat"));
}

/// Verifies RQ-VER-009.
#[test]
fn passes_a_repository_with_no_private_word() {
    let sandbox = repository("cli-clean").unwrap();
    let list = ListFile::create("clean", "quexil\n").unwrap();
    let output = run(&sandbox, Some(&list.0)).unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(text(&output.stdout), "");
}

/// Verifies RQ-VER-052.
#[test]
fn fails_on_a_word_in_a_commit_message_that_a_replace_ref_hides() {
    let (sandbox, stored) = repository_with_a_word_in_a_body("cli-replaced").unwrap();
    let clean = sandbox
        .commit_aside("second\n\nReviewed by nobody.\n", &[])
        .unwrap();
    sandbox.replace(&stored, &clean).unwrap();
    let list = ListFile::create("replaced", "zorblat\n").unwrap();
    let output = run(&sandbox, Some(&list.0)).unwrap();
    assert_eq!(
        text(&output.stdout),
        format!(
            "commit {}:3: check-private: the message holds word 1 of the private-word list. Reword the commit before it lands.\n",
            stored.short()
        )
    );
    assert_eq!(output.status.code(), Some(1));
}

/// Verifies RQ-VER-052.
#[test]
fn judges_its_own_repository_whatever_git_dir_the_caller_sets() {
    let (sandbox, stored) = repository_with_a_word_in_a_body("cli-git-dir").unwrap();
    let other = ThrowawayRepository::create("cli-git-dir-other").unwrap();
    other.write("docs/a.md", "plain\n").unwrap();
    other.commit("first\n\nA body.\n").unwrap();
    let list = ListFile::create("git-dir", "zorblat\n").unwrap();
    let output = check_private(&sandbox, Some(&list.0))
        .env("GIT_DIR", other.root().join(".git"))
        .output()
        .unwrap();
    assert_eq!(
        text(&output.stdout),
        format!(
            "commit {}:3: check-private: the message holds word 1 of the private-word list. Reword the commit before it lands.\n",
            stored.short()
        )
    );
    assert_eq!(output.status.code(), Some(1));
}
