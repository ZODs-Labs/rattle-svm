use super::*;

const HASH_A: &str = "0123456789abcdef0123456789abcdef01234567";
const HASH_B: &str = "89abcdef0123456789abcdef0123456789abcdef";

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
