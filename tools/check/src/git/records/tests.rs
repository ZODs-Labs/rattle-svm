use super::*;

const HASH_A: &str = "0123456789abcdef0123456789abcdef01234567";
const HASH_B: &str = "89abcdef0123456789abcdef0123456789abcdef";

/// Verifies RQ-VER-001.
#[test]
fn reads_each_kind_of_tree_entry() {
    let output = format!(
        "100644 blob {HASH_A}\ta b.md\0100755 blob {HASH_A}\ttools/run\0120000 blob {HASH_A}\tlink\0160000 commit {HASH_B}\tsub\0"
    );
    let kinds: Vec<_> = parse_tree(output.as_bytes())
        .unwrap()
        .into_iter()
        .map(|file| (file.path, file.kind, file.object))
        .collect();
    assert_eq!(
        kinds,
        [
            ("a b.md".to_owned(), FileKind::Regular, HASH_A.to_owned()),
            (
                "tools/run".to_owned(),
                FileKind::Executable,
                HASH_A.to_owned()
            ),
            ("link".to_owned(), FileKind::Symlink, HASH_A.to_owned()),
            ("sub".to_owned(), FileKind::Submodule, HASH_B.to_owned()),
        ]
    );
}

/// Verifies RQ-VER-001.
#[test]
fn refuses_a_tree_entry_of_an_unknown_mode() {
    let output = format!("040000 tree {HASH_A}\tfolder\0");
    assert!(parse_tree(output.as_bytes()).is_err());
}

/// Verifies RQ-VER-001.
#[test]
fn reads_a_root_commit_and_a_merge_from_the_log() {
    let output = format!(
        "{HASH_A}\0\0Ann\0ann@example.invalid\0Bo\0bo@example.invalid\0first\n\0\
         {HASH_B}\0{HASH_A} {HASH_A}\0Ann\0a@x\0Ann\0a@x\0two\n\nlines\n\0"
    );
    let commits = parse_log(output.as_bytes()).unwrap();
    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0].parents, Vec::<CommitId>::new());
    assert_eq!(commits[0].committer.name, "Bo");
    assert_eq!(commits[1].parents.len(), 2);
    assert_eq!(commits[1].message, "two\n\nlines\n");
}

/// Verifies RQ-VER-001.
#[test]
fn refuses_a_log_cut_inside_a_commit() {
    let output = format!("{HASH_A}\0\0Ann\0a@x\0");
    assert!(parse_log(output.as_bytes()).is_err());
}

/// Verifies RQ-VER-001.
#[test]
fn counts_no_lines_for_a_binary_file() {
    let changes = parse_numstat(b"3\t1\ta.md\0-\t-\tpicture.png\0").unwrap();
    let counts = |change: &Change| (change.added_lines.get(), change.deleted_lines.get());
    assert_eq!(counts(&changes[0]), (3, 1));
    assert_eq!(counts(&changes[1]), (0, 0));
}

/// Verifies RQ-VER-001.
#[test]
fn reads_only_a_full_lowercase_hash() {
    assert!(CommitId::parse(HASH_A).is_some());
    assert!(CommitId::parse(&HASH_A[..39]).is_none());
    assert!(CommitId::parse(&HASH_A.to_uppercase()).is_none());
    assert_eq!(CommitId::parse(HASH_A).unwrap().short(), "0123456789ab");
}
