use super::*;
use crate::lines::LineCount;
use crate::sandbox::ThrowawayRepository;

const ABSENT: &str = "89abcdef0123456789abcdef0123456789abcdef";

/// Verifies RQ-VER-001.
#[test]
fn lists_tracked_files_and_never_an_untracked_one() {
    let sandbox = ThrowawayRepository::create("lists-tracked").unwrap();
    sandbox.write("kept/a.md", "a").unwrap();
    sandbox.commit("first").unwrap();
    sandbox.write("loose.md", "untracked").unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();
    let paths: Vec<_> = repository
        .tracked_files()
        .unwrap()
        .into_iter()
        .map(|f| f.path)
        .collect();
    assert_eq!(paths, ["kept/a.md"]);
}

/// Verifies RQ-VER-001.
#[test]
fn reads_a_symbolic_link_as_its_target_without_following_it() {
    let sandbox = ThrowawayRepository::create("reads-link").unwrap();
    sandbox.write("real.md", "content").unwrap();
    std::os::unix::fs::symlink("real.md", sandbox.root().join("link.md")).unwrap();
    sandbox.commit("first").unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();
    let files = repository.tracked_files().unwrap();
    let link = files.iter().find(|f| f.path == "link.md").unwrap();
    assert_eq!(link.kind, FileKind::Symlink);
    assert_eq!(repository.read(link).unwrap(), b"real.md");
}

/// Verifies RQ-VER-001.
#[test]
fn reads_a_tracked_file_as_head_holds_it_whatever_the_working_tree_says() {
    let sandbox = ThrowawayRepository::create("reads-head").unwrap();
    sandbox.write("kept.md", "committed").unwrap();
    sandbox.write("gone.md", "committed too").unwrap();
    sandbox.commit("first").unwrap();
    sandbox
        .write("kept.md", "changed in the working tree only")
        .unwrap();
    sandbox.delete("gone.md").unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();
    let contents: Vec<Vec<u8>> = (repository.tracked_files().unwrap().iter())
        .map(|file| repository.read(file).unwrap())
        .collect();
    assert_eq!(contents, [b"committed too".to_vec(), b"committed".to_vec()]);
}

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

/// Verifies RQ-VER-052.
#[test]
fn reads_each_commit_as_stored_whatever_a_replace_ref_shows() {
    let sandbox = ThrowawayRepository::create("replaced").unwrap();
    sandbox.write("a.md", "1").unwrap();
    let base = sandbox.commit("base\n").unwrap();
    sandbox.write("a.md", "2").unwrap();
    let stored = sandbox.commit("stored\n\nThe body as stored.\n").unwrap();
    let shown = sandbox
        .commit_aside("shown\n\nAnother body.\n", std::slice::from_ref(&base))
        .unwrap();
    sandbox.replace(&stored, &shown).unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();
    let messages: Vec<String> = (repository.commits().unwrap().into_iter())
        .map(|commit| commit.message)
        .collect();
    assert_eq!(messages, ["base\n", "stored\n\nThe body as stored.\n"]);
}

/// Verifies RQ-VER-052.
#[test]
fn reads_the_history_as_stored_whatever_a_graft_says() {
    let sandbox = ThrowawayRepository::create("grafted").unwrap();
    sandbox.write("a.md", "1").unwrap();
    let first = sandbox.commit("first\n").unwrap();
    sandbox.write("a.md", "2").unwrap();
    sandbox.commit("hidden\n").unwrap();
    sandbox.write("a.md", "3").unwrap();
    let last = sandbox.commit("last\n").unwrap();
    sandbox.graft(&last, &[first]).unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();
    let messages: Vec<String> = (repository.commits().unwrap().into_iter())
        .map(|commit| commit.message)
        .collect();
    assert_eq!(messages, ["first\n", "hidden\n", "last\n"]);
}
