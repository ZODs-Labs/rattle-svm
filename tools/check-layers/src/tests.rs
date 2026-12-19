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
        "spec/solana/a.md",
        "tools/check/src/notes.md",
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
        "spec/a.md",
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
        tree(&["spec/x/a.md"]),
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

const PROJECT: &str =
    "{\n  \"name\": \"T\",\n  \"mounts\": {\n    \"Spec\": \"../../spec\"\n  }\n}\n";

/// Verifies RQ-VER-004.
#[test]
fn passes_an_antt_project_whose_mounts_its_row_may_import() {
    let architecture = ARCHITECTURE_TEXT.replace(
        "| `docs/` |",
        "| `theory/` | checked | `spec/` |\n| `docs/` |",
    );
    let mut files = with_text(
        tree(&["theory/x/src/A.antt", "spec/B.antt"]),
        "theory/x/antt-project.json",
        PROJECT,
    );
    files = with_text(files, "spec/antt-project.json", "{\"mounts\": {}}");
    files
        .iter_mut()
        .find(|f| f.path == ARCHITECTURE)
        .unwrap()
        .text = Some(architecture);
    assert_eq!(rendered(&files), Vec::<String>::new());
}

/// Verifies RQ-VER-004.
#[test]
fn refuses_a_mount_into_a_folder_its_row_may_not_import() {
    let files = with_text(
        tree(&["tools/x/src/A.antt"]),
        "tools/x/antt-project.json",
        PROJECT,
    );
    assert_eq!(
        rendered(&files),
        [
            "tools/x/antt-project.json:4: check-layers: tools/ may not import spec/, where the path ../../spec points. Import only what the row of tools/ lists under May import."
        ]
    );
}

/// Verifies RQ-VER-004.
#[test]
fn judges_a_mount_for_the_row_of_each_antt_file_the_project_holds() {
    let project = "{\"mounts\": {\"Docs\": \"../docs\"}}";
    let files = with_text(
        tree(&["spec/sub/A.antt", "spec/B.antt"]),
        "spec/antt-project.json",
        project,
    );
    let architecture = ARCHITECTURE_TEXT.replace(
        "| `tools/` |",
        "| `spec/sub/` | trusted | `docs/` |\n| `tools/` |",
    );
    let mut files = files;
    files
        .iter_mut()
        .find(|f| f.path == ARCHITECTURE)
        .unwrap()
        .text = Some(architecture);
    assert_eq!(
        rendered(&files),
        [
            "spec/antt-project.json:1: check-layers: spec/ may not import docs/, where the path ../docs points. Import only what the row of spec/ lists under May import."
        ]
    );
}

/// Verifies RQ-VER-004, RQ-VER-044.
#[test]
fn refuses_an_absolute_mount() {
    let files = with_text(
        tree(&[]),
        "spec/antt-project.json",
        "{\"mounts\": {\"X\": \"/opt/x\"}}",
    );
    assert_eq!(rendered(&files).len(), 1);
    assert!(rendered(&files)[0].contains("the path /opt/x is absolute"));
}

/// Verifies RQ-VER-004, RQ-VER-044.
#[test]
fn passes_a_mount_of_the_rattle_checkout_in_the_toolchain_container() {
    let files = with_text(
        tree(&[]),
        "spec/antt-project.json",
        "{\"mounts\": {\"std\": \"/rattle/antt/lib\"}}",
    );
    assert_eq!(rendered(&files), Vec::<String>::new());
}

/// Verifies RQ-VER-004, RQ-VER-044.
#[test]
fn refuses_every_other_absolute_mount() {
    for path in [
        "/home/x/lib",
        "/tmp/lib",
        "/rattle",
        "/rattle/../home/x/lib",
    ] {
        let project = format!("{{\"mounts\": {{\"X\": \"{path}\"}}}}");
        let files = with_text(tree(&[]), "spec/antt-project.json", &project);
        let found = rendered(&files);
        assert_eq!(found.len(), 1, "{path}");
        assert!(
            found[0].contains(&format!("the path {path} is absolute")),
            "{found:?}"
        );
    }
}

/// Verifies RQ-VER-044, RQ-VER-050.
#[test]
fn refuses_an_absolute_src() {
    let project = "{\"name\": \"solana\", \"src\": \"/cache/src\", \"mounts\": {\"std\": \"/rattle/antt/lib\"}}\n";
    let files = with_text(tree(&[]), "spec/solana/antt-project.json", project);
    assert_eq!(
        rendered(&files),
        [
            "spec/solana/antt-project.json:1: check-layers: the path /cache/src is absolute, so it cannot be judged on another clone. Write it relative to the file that names it."
        ]
    );
}

/// Verifies RQ-VER-050.
#[test]
fn refuses_a_src_in_a_folder_its_row_may_not_import() {
    let project = "{\"name\": \"solana\", \"src\": \"../../programs/evil/src\", \"mounts\": {}}\n";
    let mut files = with_text(
        tree(&["programs/evil/src/Lib.antt"]),
        "spec/solana/antt-project.json",
        project,
    );
    files = with_text(files, "programs/evil/antt-project.json", "{\"mounts\": {}}");
    files
        .iter_mut()
        .find(|f| f.path == ARCHITECTURE)
        .unwrap()
        .text = Some(ARCHITECTURE_TEXT.replace(
        "| `docs/` |",
        "| `programs/` | programs | nothing |\n| `docs/` |",
    ));
    assert_eq!(
        rendered(&files),
        [
            "spec/solana/antt-project.json:1: check-layers: spec/ may not import programs/, where the path ../../programs/evil/src points. Import only what the row of spec/ lists under May import."
        ]
    );
}

/// Verifies RQ-VER-050.
#[test]
fn passes_a_src_in_its_own_folder() {
    let project = "{\"name\": \"solana\", \"src\": \"./lib\", \"mounts\": {}}";
    let files = with_text(
        tree(&["spec/solana/lib/Lib.antt"]),
        "spec/solana/antt-project.json",
        project,
    );
    assert_eq!(rendered(&files), Vec::<String>::new());
}

const RATTLE_TABLE: &str = "## The dependency rule\n\n| Folder | Layer | May import |\n|---|---|---|\n| `spec/` | trusted | Rattle logic |\n| `compiler/` | compiler | `spec/`, Rattle MIR |\n| `verify/` | verification | nothing |\n| `toolchain/` | toolchain | Rattle AnTT library |\n| `docs/` | documents | nothing |\n";

fn projects(table: &str, projects: &[(&str, &str)]) -> Vec<Tracked> {
    let mut files = vec![Tracked {
        path: ARCHITECTURE.to_owned(),
        text: Some(table.to_owned()),
    }];
    for (path, text) in projects {
        files = with_text(files, path, text);
    }
    files
}

/// Verifies RQ-VER-050.
#[test]
fn refuses_a_rattle_mount_where_the_row_names_no_part_that_holds_it() {
    let files = projects(
        RATTLE_TABLE,
        &[
            (
                "verify/probe/antt-project.json",
                "{\"name\": \"probe\", \"mounts\": {\"std\": \"/rattle/antt/lib\"}}\n",
            ),
            (
                "compiler/x/antt-project.json",
                "{\"name\": \"x\", \"mounts\": {\"logic\": \"/rattle/rattle/logic/statements\"}}\n",
            ),
        ],
    );
    assert_eq!(
        rendered(&files),
        [
            "compiler/x/antt-project.json:1: check-layers: compiler/ may import no part of Rattle that holds the path /rattle/rattle/logic/statements. Import only what the row of compiler/ lists under May import.",
            "verify/probe/antt-project.json:1: check-layers: verify/ may import no part of Rattle that holds the path /rattle/antt/lib. Import only what the row of verify/ lists under May import.",
        ]
    );
}

/// Verifies RQ-VER-050.
#[test]
fn passes_a_rattle_path_that_a_part_the_row_names_holds() {
    let files = projects(
        RATTLE_TABLE,
        &[
            (
                "spec/antt-project.json",
                "{\"mounts\": {\"G\": \"/rattle/rattle/logic/guarantees\", \"native\": \"/rattle/antt/lib/native\"}}",
            ),
            (
                "compiler/x/antt-project.json",
                "{\"mounts\": {\"L\": \"/rattle/rattle/logic/semantics/language\", \"std\": \"/rattle/antt/lib\"}}",
            ),
            (
                "toolchain/tests/p/antt-project.json",
                "{\"mounts\": {\"std\": \"/rattle/antt/lib\"}}",
            ),
        ],
    );
    assert_eq!(rendered(&files), Vec::<String>::new());
}

/// Verifies RQ-VER-050.
#[test]
fn refuses_a_rattle_src_where_the_row_names_no_part_that_holds_it() {
    let files = projects(
        RATTLE_TABLE,
        &[(
            "toolchain/p/antt-project.json",
            "{\"src\": \"/rattle/rattle/logic/guarantees/src\", \"mounts\": {}}",
        )],
    );
    assert_eq!(
        rendered(&files),
        [
            "toolchain/p/antt-project.json:1: check-layers: toolchain/ may import no part of Rattle that holds the path /rattle/rattle/logic/guarantees/src. Import only what the row of toolchain/ lists under May import."
        ]
    );
}

/// Verifies RQ-VER-050.
#[test]
fn refuses_an_antt_path_that_leads_out_of_the_repository() {
    let files = projects(
        RATTLE_TABLE,
        &[
            (
                "verify/probe/antt-project.json",
                "{\"mounts\": {\"std\": \"../../../rattle/antt/lib\"}}",
            ),
            (
                "spec/solana/antt-project.json",
                "{\"src\": \"../../../cache/src\", \"mounts\": {}}",
            ),
        ],
    );
    assert_eq!(
        rendered(&files),
        [
            "spec/solana/antt-project.json:1: check-layers: the path ../../../cache/src leads out of the repository, where the toolchain's container puts the Rattle checkout and AnTT's cache. Write a path that stays in the repository, or a path below /rattle/ for Rattle's files.",
            "verify/probe/antt-project.json:1: check-layers: the path ../../../rattle/antt/lib leads out of the repository, where the toolchain's container puts the Rattle checkout and AnTT's cache. Write a path that stays in the repository, or a path below /rattle/ for Rattle's files.",
        ]
    );
}

const BOOTSTRAP_TABLE: &str = "## The dependency rule\n\n| Folder | Layer | May import |\n|---|---|---|\n| `compiler/` | compiler | Rattle MIR, Rattle bootstrap backend, Rattle AnTT library |\n| `compiler/proof/` | compiler proof | `compiler/`, Rattle logic, Rattle bootstrap proof, Rattle AnTT library |\n| `programs/` | programs | Rattle AnTT library |\n| `docs/` | documents | nothing |\n";

/// Verifies RQ-VER-050.
#[test]
fn passes_the_bootstrap_folders_on_the_rows_that_name_their_part() {
    let files = projects(
        BOOTSTRAP_TABLE,
        &[
            (
                "compiler/words/antt-project.json",
                "{\"mounts\": {\"RattleMini\": \"/rattle/rattle/bootstrap/backend\", \"RattleLinux\": \"/rattle/rattle/logic/linux/calls\"}}",
            ),
            (
                "compiler/proof/antt-project.json",
                "{\"mounts\": {\"RattleMiniProof\": \"/rattle/rattle/bootstrap/proof\", \"X86\": \"/rattle/rattle/compiler/backend/refinement/model/source/x86\", \"RattleThreads\": \"/rattle/rattle/compiler/backend/refinement/threads\"}}",
            ),
            (
                "programs/p/antt-project.json",
                "{\"mounts\": {\"std\": \"/rattle/antt/lib\"}}",
            ),
        ],
    );
    assert_eq!(rendered(&files), Vec::<String>::new());
}

/// Verifies RQ-VER-050.
#[test]
fn refuses_bootstrap_folders_that_no_part_on_the_row_holds() {
    let files = projects(
        BOOTSTRAP_TABLE,
        &[
            (
                "compiler/link/antt-project.json",
                "{\"mounts\": {\"T\": \"/rattle/rattle/compiler/backend/refinement/behavior/tests\"}}",
            ),
            (
                "compiler/words/antt-project.json",
                "{\"mounts\": {\"X86\": \"/rattle/rattle/compiler/backend/refinement/model/source/x86\"}}",
            ),
            (
                "compiler/proof/antt-project.json",
                "{\"mounts\": {\"Rattle.x86_processor\": \"/rattle/rattle/build/mounts/x86_processor\"}}",
            ),
            (
                "programs/p/antt-project.json",
                "{\"mounts\": {\"RattleMini\": \"/rattle/rattle/bootstrap/backend\"}}",
            ),
        ],
    );
    assert_eq!(
        rendered(&files),
        [
            "compiler/link/antt-project.json:1: check-layers: compiler/ may import no part of Rattle that holds the path /rattle/rattle/compiler/backend/refinement/behavior/tests. Import only what the row of compiler/ lists under May import.",
            "compiler/proof/antt-project.json:1: check-layers: compiler/proof/ may import no part of Rattle that holds the path /rattle/rattle/build/mounts/x86_processor. Import only what the row of compiler/proof/ lists under May import.",
            "compiler/words/antt-project.json:1: check-layers: compiler/ may import no part of Rattle that holds the path /rattle/rattle/compiler/backend/refinement/model/source/x86. Import only what the row of compiler/ lists under May import.",
            "programs/p/antt-project.json:1: check-layers: programs/ may import no part of Rattle that holds the path /rattle/rattle/bootstrap/backend. Import only what the row of programs/ lists under May import.",
        ]
    );
}

/// Verifies RQ-VER-004.
#[test]
fn judges_an_antt_file_by_the_nearest_project_above_it() {
    let table = "## The dependency rule\n\n| Folder | Layer | May import |\n|---|---|---|\n| `a/` | a | `b/` |\n| `a/p/c/` | c | nothing |\n| `b/` | b | nothing |\n| `docs/` | documents | nothing |\n";
    let files: Vec<Tracked> = [
        (ARCHITECTURE, table),
        ("a/antt-project.json", "{\"mounts\":{}}"),
        ("a/p/antt-project.json", "{\"mounts\":{\"B\":\"../../b\"}}"),
        ("a/p/c/X.antt", ""),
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
            "a/p/antt-project.json:1: check-layers: a/p/c/ may not import b/, where the path ../../b points. Import only what the row of a/p/c/ lists under May import."
        ]
    );
}

/// Verifies RQ-VER-004.
#[test]
fn refuses_an_antt_file_in_no_project() {
    let files = with_text(
        tree(&["spec/A.antt"]),
        "spec/other/antt-project.json",
        "{\"mounts\": {}}",
    );
    assert_eq!(
        rendered(&files),
        [
            "spec/A.antt: check-layers: this AnTT file is in no project, so check-layers cannot read its imports. Add an antt-project.json in its folder or a folder above it."
        ]
    );
}

/// Verifies RQ-VER-004.
#[test]
fn cannot_run_on_a_project_file_it_cannot_read_and_says_where() {
    let files = with_text(tree(&[]), "spec/antt-project.json", "{\n\"mounts\": 3\n}");
    assert_eq!(
        judge(&files).unwrap_err().problem(),
        "spec/antt-project.json:2: the project file cannot be read: `mounts` is not an object"
    );
}

/// Verifies RQ-VER-004.
#[test]
fn refuses_rattle_and_bazel_files_outright() {
    let files = tree(&["spec/a.rt", "spec/BUILD.bazel"]);
    assert_eq!(
        rendered(&files),
        [
            "spec/BUILD.bazel: check-layers: check-layers cannot read the imports of a Bazel file yet. Extend check-layers to read them before adding one.",
            "spec/a.rt: check-layers: check-layers cannot read the imports of a Rattle file yet. Extend check-layers to read them before adding one.",
        ]
    );
}

/// Verifies RQ-VER-004.
#[test]
fn refuses_a_rust_file_in_no_cargo_package() {
    let files = with_text(
        tree(&["tools/a/src/lib.rs", "tools/loose.rs"]),
        "tools/a/Cargo.toml",
        "[package]\nname = \"a\"\n",
    );
    assert_eq!(
        rendered(&files),
        [
            "tools/loose.rs: check-layers: this Rust file is in no Cargo package, so check-layers cannot read its imports. Move it into a package, or extend check-layers to read the crate that holds it."
        ]
    );
}

/// Verifies RQ-VER-004.
#[test]
fn reads_every_antt_project_file() {
    assert!(needs_text("toolchain/tests/false/antt-project.json"));
}
