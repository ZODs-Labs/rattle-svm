use super::*;

const ARCHITECTURE_TEXT: &str = "## The dependency rule\n\n| Folder | Layer | May import |\n|---|---|---|\n| `spec/` | trusted | Rattle logic |\n| `tools/` | tools | nothing |\n| `docs/` | documents | nothing |\n";

fn tree(paths: &[&str]) -> Vec<Tracked> {
    let mut files: Vec<Tracked> = paths
        .iter()
        .map(|path| Tracked {
            path: (*path).to_owned(),
            text: None,
        })
        .collect();
    files.push(Tracked {
        path: ARCHITECTURE.to_owned(),
        text: Some(ARCHITECTURE_TEXT.to_owned()),
    });
    files
}

fn rendered(files: &[Tracked]) -> Vec<String> {
    let mut findings = judge(files).unwrap();
    findings.sort();
    findings.iter().map(|f| f.render(CHECK)).collect()
}

/// Verifies RQ-VER-002.
#[test]
fn passes_files_in_folders_with_rows_and_files_at_the_root() {
    let files = tree(&[
        "README.md",
        ".gitignore",
        "spec/solana/A.antt",
        "tools/check/src/lib.rs",
    ]);
    assert_eq!(rendered(&files), Vec::<String>::new());
}

/// Verifies RQ-VER-002.
#[test]
fn refuses_each_folder_that_no_row_covers_once() {
    let files = tree(&[
        "newdir/a.md",
        "newdir/b.md",
        "newdir/sub/c.md",
        ".github/ci.yml",
        "spec/a.antt",
    ]);
    assert_eq!(
        rendered(&files),
        [
            ".github/: check-layers: no row of the dependency table in docs/ARCHITECTURE.md covers this folder. Add a row for it, or move its files into a folder that has one.",
            "newdir/: check-layers: no row of the dependency table in docs/ARCHITECTURE.md covers this folder. Add a row for it, or move its files into a folder that has one.",
            "newdir/sub/: check-layers: no row of the dependency table in docs/ARCHITECTURE.md covers this folder. Add a row for it, or move its files into a folder that has one.",
        ]
    );
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_run_without_the_architecture_document() {
    let files = vec![Tracked {
        path: "spec/a.antt".to_owned(),
        text: None,
    }];
    let error = judge(&files).unwrap_err();
    assert_eq!(
        error.problem(),
        "docs/ARCHITECTURE.md is missing, so there is no dependency table to judge by"
    );
}

/// Verifies RQ-VER-002.
#[test]
fn cannot_run_on_a_table_it_cannot_read_and_says_where() {
    let mut files = tree(&[]);
    files[0].text = Some("## The dependency rule\n\n| Folder | Layer |\n".to_owned());
    let error = judge(&files).unwrap_err();
    assert_eq!(
        error.problem(),
        "docs/ARCHITECTURE.md:3: the dependency table cannot be read: the table's columns are not exactly Folder, Layer, May import"
    );
}

/// Verifies RQ-VER-002.
#[test]
fn reads_only_the_architecture_document() {
    assert!(needs_text(ARCHITECTURE));
    assert!(!needs_text("docs/STANDARD.md"));
}
