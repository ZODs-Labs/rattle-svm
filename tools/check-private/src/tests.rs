use super::*;
use check::git::Repository;
use check::sandbox::ThrowawayRepository;

fn list() -> WordList {
    WordList::parse("# invented words\nzorblat\nquexil\n").unwrap()
}

fn rendered(findings: &[Finding]) -> Vec<String> {
    let mut findings = findings.to_vec();
    findings.sort();
    findings.iter().map(|f| f.render(CHECK)).collect()
}

/// Verifies RQ-VER-009.
#[test]
fn passes_a_file_with_no_private_word() {
    assert_eq!(
        rendered(&judge_file("docs/a.md", b"plain text\n", &list())),
        Vec::<String>::new()
    );
}

/// Verifies RQ-VER-009, RQ-VER-045.
#[test]
fn refuses_a_word_in_a_line_and_names_the_line_of_the_list_not_the_word() {
    assert_eq!(
        rendered(&judge_file("docs/a.md", b"one\ntwo Quexil\n", &list())),
        [
            "docs/a.md:2: check-private: the line holds word 3 of the private-word list. Remove the word; nothing on the list may be published."
        ]
    );
}

/// Verifies RQ-VER-009, RQ-VER-045.
#[test]
fn refuses_a_word_in_a_path_and_masks_it_in_every_finding() {
    assert_eq!(
        rendered(&judge_file("docs/zorblat/a.md", b"zorblat\n", &list())),
        [
            "docs/[word 2]/a.md: check-private: the path holds word 2 of the private-word list. Rename it so that its path holds no private word.",
            "docs/[word 2]/a.md:1: check-private: the line holds word 2 of the private-word list. Remove the word; nothing on the list may be published.",
        ]
    );
}

/// Verifies RQ-VER-009.
#[test]
fn refuses_a_word_in_the_bytes_of_a_binary_file() {
    let contents = b"\x89PNG\0\x01zorblat\0\xff";
    assert_eq!(judge_file("assets/a.png", contents, &list()).len(), 1);
}

/// Verifies RQ-VER-009.
#[test]
fn refuses_a_tracked_local_file_whatever_its_case() {
    for path in ["NOTES.local.md", "docs/AGENTS.LOCAL.MD"] {
        assert_eq!(
            rendered(&judge_file(path, b"", &list())),
            [format!(
                "{path}: check-private: a local file is tracked. Remove it from git with `git rm --cached` and keep it untracked."
            )]
        );
    }
    assert_eq!(judge_file("docs/local.md", b"", &list()), Vec::new());
}

/// Verifies RQ-VER-009.
#[test]
fn refuses_a_word_in_any_commit_message_identity_or_email_in_the_history() {
    let sandbox = ThrowawayRepository::create("private-history").unwrap();
    sandbox.write("a.md", "a").unwrap();
    sandbox.commit("first\n\nbody names Zorblat\n").unwrap();
    sandbox.write("a.md", "b").unwrap();
    let person = Identity {
        name: "Quexil Person".to_owned(),
        email: "p@zorblat.invalid".to_owned(),
    };
    sandbox.commit_by("second\n", &person).unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();
    let commits = repository.commits().unwrap();
    let findings: Vec<Finding> = commits
        .iter()
        .flat_map(|commit| judge_commit(commit, &list()))
        .collect();
    let first = commits[0].id.short();
    let second = commits[1].id.short();
    let mut expected = vec![
        format!(
            "commit {first}:3: check-private: the message holds word 2 of the private-word list. Reword the commit before it lands."
        ),
        format!(
            "commit {second}: check-private: the author's email holds word 2 of the private-word list. Commit again under an identity that holds no private word."
        ),
        format!(
            "commit {second}: check-private: the author's name holds word 3 of the private-word list. Commit again under an identity that holds no private word."
        ),
        format!(
            "commit {second}: check-private: the committer's email holds word 2 of the private-word list. Commit again under an identity that holds no private word."
        ),
        format!(
            "commit {second}: check-private: the committer's name holds word 3 of the private-word list. Commit again under an identity that holds no private word."
        ),
    ];
    expected.sort();
    assert_eq!(rendered(&findings), expected);
}
