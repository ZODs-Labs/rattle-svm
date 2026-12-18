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

fn with_text(mut files: Vec<Tracked>, path: &str, text: &str) -> Vec<Tracked> {
    files.push(Tracked {
        path: path.to_owned(),
        text: Some(text.to_owned()),
    });
    files
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_a_path_dependency_into_a_folder_its_row_may_not_import() {
    let files = with_text(
        tree(&["spec/x/a.rs"]),
        "tools/a/Cargo.toml",
        "[package]\nname = \"a\"\n\n[dependencies]\nx = { path = \"../../spec/x\" }\n",
    );
    assert_eq!(
        rendered(&files),
        [
            "tools/a/Cargo.toml:5: check-layers: tools/ may not import spec/, where the path ../../spec/x points. Import only what the row of tools/ lists under May import."
        ]
    );
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_a_package_that_imports_a_row_inside_its_own_folder() {
    let table = "## The dependency rule\n\n| Folder | Layer | May import |\n|---|---|---|\n| `spec/` | trusted | Rattle logic |\n| `compiler/` | compiler | `spec/` |\n| `compiler/proof/` | proof | `spec/`, `compiler/` |\n| `docs/` | documents | nothing |\n";
    let words = "[package]\nname = \"words\"\n\n[dependencies]\np = { path = \"../proof/p\" }\n";
    let proof = "[package]\nname = \"p\"\n\n[dependencies]\nwords = { path = \"../../words\" }\n";
    let files: Vec<Tracked> = [
        (ARCHITECTURE, table),
        ("compiler/words/Cargo.toml", words),
        ("compiler/proof/p/Cargo.toml", proof),
    ]
    .into_iter()
    .map(|(path, text)| Tracked {
        path: path.to_owned(),
        text: Some(text.to_owned()),
    })
    .collect();
    assert_eq!(
        rendered(&files),
        [
            "compiler/words/Cargo.toml:5: check-layers: compiler/ may not import compiler/proof/, where the path ../proof/p points. Import only what the row of compiler/ lists under May import."
        ]
    );
}

/// Verifies RQ-VER-003.
#[test]
fn passes_imports_within_a_row_and_paths_outside_the_repository() {
    let manifest = "[workspace]\nmembers = [\"a\", \"b/*\"]\n[dependencies]\nc = { path = \"../c\" }\nd = { path = \"../../../elsewhere/d\" }\n";
    let files = with_text(tree(&[]), "tools/x/Cargo.toml", manifest);
    assert_eq!(rendered(&files), Vec::<String>::new());
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_a_workspace_member_in_a_folder_with_no_row() {
    let files = with_text(
        tree(&[]),
        "tools/Cargo.toml",
        "[workspace]\nmembers = [\n  \"../verify/*\",\n]\n",
    );
    assert_eq!(
        rendered(&files),
        [
            "tools/Cargo.toml:3: check-layers: the path ../verify/ points into verify/, which no row of the dependency table covers. Add a row for that folder to docs/ARCHITECTURE.md."
        ]
    );
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_a_patch_entry_against_the_rule() {
    let files = with_text(
        tree(&[]),
        "tools/Cargo.toml",
        "[patch.crates-io]\nx = { path = \"../spec/x\" }\n",
    );
    assert_eq!(rendered(&files).len(), 1);
    assert!(
        rendered(&files)[0]
            .starts_with("tools/Cargo.toml:2: check-layers: tools/ may not import spec/")
    );
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_a_build_script_in_a_folder_its_row_may_not_import() {
    let files = with_text(
        tree(&[]),
        "tools/Cargo.toml",
        "[package]\nname = \"t\"\nbuild = \"../spec/build.rs\"\n",
    );
    assert_eq!(rendered(&files).len(), 1);
    assert!(
        rendered(&files)[0]
            .starts_with("tools/Cargo.toml:3: check-layers: tools/ may not import spec/")
    );
}

/// Verifies RQ-VER-003, RQ-VER-044.
#[test]
fn refuses_an_absolute_path_dependency() {
    let files = with_text(
        tree(&[]),
        "tools/Cargo.toml",
        "[dependencies]\nx = { path = \"/opt/x\" }\n",
    );
    assert_eq!(
        rendered(&files),
        [
            "tools/Cargo.toml:2: check-layers: the path /opt/x is absolute, so it cannot be judged on another clone. Write it relative to the file that names it."
        ]
    );
}

/// Verifies RQ-VER-003.
#[test]
fn refuses_the_imports_of_a_manifest_whose_folder_has_no_row() {
    let files = with_text(
        tree(&[]),
        "Cargo.toml",
        "[workspace]\nmembers = [\"tools/a\"]\n",
    );
    assert_eq!(
        rendered(&files),
        [
            "Cargo.toml: check-layers: the folder of this file has no row in the dependency table, so its imports cannot be judged. Move it into a folder that has a row."
        ]
    );
}

/// Verifies RQ-VER-003.
#[test]
fn cannot_run_on_a_manifest_it_cannot_read_and_says_where() {
    let files = with_text(tree(&[]), "tools/Cargo.toml", "[package]\nname = \"a\n");
    assert_eq!(
        judge(&files).unwrap_err().problem(),
        "tools/Cargo.toml:2: the manifest cannot be read: a string is not closed on its line"
    );
}

/// Verifies RQ-VER-003.
#[test]
fn reads_every_cargo_manifest() {
    assert!(needs_text("Cargo.toml"));
    assert!(needs_text("tools/check/Cargo.toml"));
    assert!(!needs_text("tools/Cargo.lock"));
}
