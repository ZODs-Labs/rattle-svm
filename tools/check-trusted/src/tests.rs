use super::*;

const ARCHITECTURE_TEXT: &str = "# Architecture\n\n\
    | Seam | Between |\n|---|---|\n| S5 Trace format | built programs and the simulator |\n\n\
    ## The dependency rule\n\n\
    | Folder | Layer | May import |\n|---|---|---|\n\
    | spec/ | specification | spec/solana/, Rattle logic |\n\
    | spec/solana/ | specification | spec/, Rattle logic |\n\
    | toolchain/ | toolchain | Rattle AnTT library |\n\
    | docs/ | documents | nothing |\n";

/// The list down to its first row, which is line 7. The text above the table names `spec/`.
const LIST_HEAD: &str = "# Trusted base\n\n\
    The files of our own model in `spec/` join this list when they are written.\n\n\
    | What | Version | In use | Why it is believed | What it does not cover |\n\
    |---|---|---|---|---|\n";

const TARGET: &str = "spec/solana/src/Target.antt";

/// A row of the list with these What, Version and Why cells.
fn row(what: &str, version: &str, why: &str) -> String {
    format!("| {what} | {version} | In use | {why} | Nothing else |\n")
}

/// The architecture, the list with `rows`, and the tracked `files`, whose text is not read.
fn tree(rows: &[String], files: &[&str]) -> Vec<Tracked> {
    let mut tree = vec![
        Tracked {
            path: ARCHITECTURE.to_owned(),
            text: Some(ARCHITECTURE_TEXT.to_owned()),
        },
        Tracked {
            path: TRUSTED_LIST.to_owned(),
            text: Some(format!("{LIST_HEAD}{}", rows.concat())),
        },
    ];
    tree.extend(files.iter().map(|path| Tracked {
        path: (*path).to_owned(),
        text: None,
    }));
    tree
}

fn rendered(files: &[Tracked]) -> Vec<String> {
    let mut findings = judge(files).unwrap();
    findings.sort();
    findings.iter().map(|f| f.render(CHECK)).collect()
}

/// The refusal of the file at `path`, in spec/, that no row lists.
fn unlisted(path: &str) -> String {
    format!(
        "{path}: check-trusted: the file is in spec/, whose files are believed without proof, and no row of docs/assurance/TRUSTED.md names it, or a folder below spec/ that holds it, in its What or Version cell. Name it, or a folder below spec/ that holds it, in the What or Version cell of a row that says why it is believed."
    )
}

/// Verifies RQ-VER-058.
#[test]
fn refuses_a_file_in_spec_that_no_row_names() {
    let rows = [row(
        "AnTT",
        "Pinned by `toolchain/antt.sha256`",
        "Its kernel",
    )];
    let files = tree(&rows, &[TARGET, "toolchain/antt.sha256"]);
    assert_eq!(rendered(&files), [unlisted(TARGET)]);
}

/// Verifies RQ-VER-058.
#[test]
fn refuses_an_unlisted_file_anywhere_in_spec() {
    let rows = [row("Solana's model, `spec/solana/`", "Ours", "Tested")];
    let files = tree(&rows, &[TARGET, "spec/machine/Step.antt"]);
    assert_eq!(rendered(&files), [unlisted("spec/machine/Step.antt")]);
}

/// Verifies RQ-VER-058.
#[test]
fn lists_a_file_in_spec_by_a_folder_that_holds_it_in_the_what_cell() {
    for folder in ["`spec/solana/`", "`spec/solana`", "`./spec/solana/`"] {
        let rows = [row(&format!("Our model, {folder}"), "Ours", "Tested")];
        assert_eq!(
            rendered(&tree(&rows, &[TARGET])),
            Vec::<String>::new(),
            "{folder}"
        );
    }
}

/// Verifies RQ-VER-058.
#[test]
fn lists_a_file_in_spec_by_its_own_path_in_the_version_cell() {
    let rows = [row(
        "Solana's target",
        &format!("`{TARGET}`, ours"),
        "Tested",
    )];
    assert_eq!(rendered(&tree(&rows, &[TARGET])), Vec::<String>::new());
}

/// Verifies RQ-VER-058.
#[test]
fn does_not_list_a_file_by_the_whole_trusted_layer() {
    for layer in ["`spec/`", "`spec`", "`./spec/`"] {
        let rows = [row(&format!("Our model, {layer}"), "Ours", "Tested")];
        assert_eq!(
            rendered(&tree(&rows, &[TARGET])),
            [unlisted(TARGET)],
            "{layer}"
        );
    }
}

/// Verifies RQ-VER-058.
#[test]
fn does_not_list_a_file_in_spec_that_a_row_names_only_in_a_later_cell() {
    let rows = [row(
        "Solana's target",
        "Ours",
        &format!("Read in `{TARGET}`"),
    )];
    assert_eq!(rendered(&tree(&rows, &[TARGET])), [unlisted(TARGET)]);
}

/// Verifies RQ-VER-058.
#[test]
fn does_not_list_a_file_by_a_folder_whose_name_it_only_starts_with() {
    let rows = [row("`spec/sol/`", "Ours", "Tested")];
    let files = tree(&rows, &[TARGET, "spec/sol/Lib.antt"]);
    assert_eq!(rendered(&files), [unlisted(TARGET)]);
}

/// Verifies RQ-VER-058.
#[test]
fn does_not_list_a_file_by_a_path_that_only_starts_its_name() {
    let rows = [row("`spec/sol`", "Ours", "Tested")];
    let files = tree(&rows, &[TARGET, "spec/sol/Lib.antt"]);
    assert_eq!(rendered(&files), [unlisted(TARGET)]);
}

/// Verifies RQ-VER-058.
#[test]
fn asks_nothing_of_a_file_outside_spec() {
    let rows = [row("AnTT", "Ours", "Its kernel")];
    let files = tree(
        &rows,
        &["toolchain/run-antt", "docs/spec/notes.md", "specs/a.md"],
    );
    assert_eq!(rendered(&files), Vec::<String>::new());
}

/// Verifies RQ-VER-058.
#[test]
fn passes_while_spec_holds_no_file_though_the_text_above_the_table_names_it() {
    let rows = [row("AnTT", "Ours", "Its kernel")];
    assert_eq!(rendered(&tree(&rows, &[])), Vec::<String>::new());
}

/// Verifies RQ-VER-058.
#[test]
fn refuses_a_row_of_the_list_without_a_cell_for_each_column() {
    let rows = ["| AnTT | Ours | In use | Its kernel |\n".to_owned()];
    assert_eq!(
        rendered(&tree(&rows, &[])),
        [
            "docs/assurance/TRUSTED.md:7: check-trusted: the row has 4 cells, not 5. Give every column one cell, and keep `|` out of the text."
        ]
    );
}

/// Verifies RQ-VER-058.
#[test]
fn cannot_run_without_the_list_or_the_architecture() {
    let without = |missing: &str| -> Vec<Tracked> {
        (tree(&[], &[]).into_iter())
            .filter(|file| file.path != missing)
            .collect()
    };
    assert_eq!(
        judge(&without(TRUSTED_LIST)).unwrap_err().problem(),
        "docs/assurance/TRUSTED.md is not tracked"
    );
    assert_eq!(
        judge(&without(ARCHITECTURE)).unwrap_err().problem(),
        "docs/ARCHITECTURE.md is missing, so there is no dependency table to judge by"
    );
}

/// Verifies RQ-VER-058.
#[test]
fn cannot_run_when_the_dependency_table_cannot_be_read() {
    let mut files = tree(&[], &[TARGET]);
    files[0].text = Some("# Architecture\n\n| Seam | Between |\n|---|---|\n".to_owned());
    assert_eq!(
        judge(&files).unwrap_err().problem(),
        "docs/ARCHITECTURE.md:1: the dependency table cannot be read: there is no heading `## The dependency rule`"
    );
}

/// Verifies RQ-VER-058.
#[test]
fn reads_the_text_of_the_list_and_the_architecture_only() {
    assert!(needs_text(TRUSTED_LIST) && needs_text(ARCHITECTURE));
    assert!(!needs_text(TARGET) && !needs_text("docs/assurance/TRACE.md"));
}

/// The refusal of a path that the row at line 7 names outside its Version cell.
fn untracked(path: &str) -> String {
    format!(
        "docs/assurance/TRUSTED.md:7: check-trusted: the row names `{path}`, which is neither a tracked file nor a folder that holds one. Correct the path, or take it out of the row."
    )
}

/// Verifies RQ-VER-058.
#[test]
fn refuses_a_path_that_a_row_names_and_git_does_not_track() {
    let why = "Run by `toolchain/run-antt`, as `docs/gone.md` says";
    let files = tree(&[row("AnTT", "Ours", why)], &["toolchain/run-antt"]);
    assert_eq!(rendered(&files), [untracked("docs/gone.md")]);
}

/// Verifies RQ-VER-058.
#[test]
fn refuses_a_path_that_only_starts_the_name_of_a_tracked_file() {
    let why = "Pinned in `toolchain/rattle`";
    let files = tree(&[row("Rattle", "Ours", why)], &["toolchain/rattle.rev"]);
    assert_eq!(rendered(&files), [untracked("toolchain/rattle")]);
}

/// Verifies RQ-VER-058.
#[test]
fn refuses_a_pin_that_git_does_not_track() {
    let version = "As Rattle builds it, pinned by `toolchain/antt.sha256`";
    let files = tree(
        &[row("AnTT", version, "Its kernel")],
        &["toolchain/rattle.rev"],
    );
    assert_eq!(
        rendered(&files),
        [
            "docs/assurance/TRUSTED.md:7: check-trusted: the Version cell names `toolchain/antt.sha256`, which is neither a tracked file nor a folder that holds one, so the version that the row trusts is not pinned. Name the tracked file that holds the pin."
        ]
    );
}

/// Verifies RQ-VER-058.
#[test]
fn passes_a_named_file_a_named_folder_and_a_pin_that_git_tracks() {
    let rows = [row(
        "The base image, built in `toolchain/`",
        "Pinned by its digest in `toolchain/Dockerfile`",
        "Built by `toolchain/build-antt`",
    )];
    let files = tree(&rows, &["toolchain/Dockerfile", "toolchain/build-antt"]);
    assert_eq!(rendered(&files), Vec::<String>::new());
}

/// Verifies RQ-VER-058.
#[test]
fn refuses_a_file_named_as_a_folder_and_a_folder_that_holds_no_tracked_file() {
    let rows = [row(
        "`toolchain/run-antt/`",
        "Ours",
        "As `docs/empty/` says",
    )];
    let files = tree(&rows, &["toolchain/run-antt", "docs/emptyish.md"]);
    assert_eq!(
        rendered(&files),
        [untracked("docs/empty/"), untracked("toolchain/run-antt/")]
    );
}

/// Verifies RQ-VER-058.
#[test]
fn reads_the_first_word_of_a_code_span_as_its_path() {
    let why = "Run as `toolchain/run-antt <folder> antt check`, never as `toolchain/gone <folder>`";
    let files = tree(&[row("AnTT", "Ours", why)], &["toolchain/run-antt"]);
    assert_eq!(rendered(&files), [untracked("toolchain/gone")]);
}

/// Verifies RQ-VER-058.
#[test]
fn reads_a_path_written_from_the_current_folder_without_its_leading_dot() {
    let why = "Run as `./toolchain/run-antt <folder>`, never as `./toolchain/gone`";
    let files = tree(&[row("AnTT", "Ours", why)], &["toolchain/run-antt"]);
    assert_eq!(rendered(&files), [untracked("toolchain/gone")]);
}

/// Verifies RQ-VER-058.
#[test]
fn reads_the_folders_of_ours_from_the_dependency_table() {
    let why = "Read in `docs/gone.md` and `verify/gone.md`, a folder that has no row";
    let files = tree(&[row("AnTT", "Ours", why)], &[]);
    assert_eq!(rendered(&files), [untracked("docs/gone.md")]);
}

/// Verifies RQ-VER-058.
#[test]
fn reads_no_path_but_the_first_word_of_a_closed_code_span_and_none_of_rattle() {
    let rows = [row(
        "Rattle's model, `rattle/docs/THREAT_MODEL.md`, `antt/README.md`",
        "`anthropics/rattle` at `3237c1496bb7566637d2bacf51c67d8c984d4e56`",
        "As docs/gone.md, `RATTLE_DIR=x docs/gone.md`, `specs/`, `stable/` and `docs/open.md say",
    )];
    assert_eq!(rendered(&tree(&rows, &[])), Vec::<String>::new());
}
