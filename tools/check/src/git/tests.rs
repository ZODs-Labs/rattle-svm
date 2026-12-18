use super::*;
use crate::lines::LineCount;
use crate::sandbox::ThrowawayRepository;

const ABSENT: &str = "89abcdef0123456789abcdef0123456789abcdef";

/// Verifies RQ-VER-001.
#[test]
fn reads_the_history_after_a_base_with_its_changes_and_trees() {
    let sandbox = ThrowawayRepository::create("reads-history").unwrap();
    sandbox.write("a.md", "1\n").unwrap();
    let base = sandbox.commit("base").unwrap();
    sandbox.write("docs/b.md", "1\n2\n").unwrap();
    let second = sandbox.commit("second\n\nbody\n").unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();

    let commits = repository.commits_after(&base).unwrap();
    assert_eq!(commits.len(), 1);
    assert_eq!(commits[0].id, second);
    assert_eq!(commits[0].message, "second\n\nbody\n");
    assert_eq!(commits[0].author.name, "Test Author");
    assert_eq!(repository.commits().unwrap().len(), 2);

    let changes = repository.changes(&second).unwrap();
    assert_eq!(
        changes,
        [Change {
            path: "docs/b.md".to_owned(),
            added_lines: LineCount::new(2),
            deleted_lines: LineCount::default(),
        }]
    );
    let tree = repository.tree_paths(&second).unwrap();
    assert!(tree.contains("docs") && tree.contains("docs/b.md") && tree.contains("a.md"));
}

/// Verifies RQ-VER-001.
#[test]
fn knows_which_commits_the_history_contains() {
    let sandbox = ThrowawayRepository::create("contains").unwrap();
    sandbox.write("a.md", "1").unwrap();
    let first = sandbox.commit("first").unwrap();
    sandbox.write("a.md", "2").unwrap();
    let aside = sandbox
        .commit_aside("aside", std::slice::from_ref(&first))
        .unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();
    assert!(repository.contains(&first).unwrap());
    assert!(!repository.contains(&aside).unwrap());
    assert!(
        !repository
            .contains(&CommitId::parse(ABSENT).unwrap())
            .unwrap()
    );
}

/// Verifies RQ-VER-001.
#[test]
fn reads_no_commit_in_a_repository_without_one() {
    let sandbox = ThrowawayRepository::create("empty-history").unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();
    assert_eq!(repository.commits().unwrap(), Vec::<Commit>::new());
}
