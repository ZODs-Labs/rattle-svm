//! Runs `write-cases` as `check-vectors` does, and checks what it writes, prints and refuses.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const WRITE_CASES: &str = env!("CARGO_BIN_EXE_write-cases");
const READ_VECTORS: &str = env!("CARGO_BIN_EXE_read-vectors");

/// A scratch folder, removed when the test ends, whether it passed or not.
struct Scratch(PathBuf);

impl Scratch {
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("cannot remove {}: {error}", self.0.display());
        }
    }
}

fn scratch_folder(test: &str) -> io::Result<Scratch> {
    let folder = std::env::temp_dir().join(format!("write-cases-{test}-{}", std::process::id()));
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::create_dir_all(&folder)?;
    Ok(Scratch(folder))
}

fn write_cases(fixtures: &Path, folder: &Path) -> io::Result<Output> {
    Command::new(WRITE_CASES).arg(fixtures).arg(folder).output()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Every file below `folder`, by its path below it.
fn files_below(folder: &Path) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(&next)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let below = path.strip_prefix(folder).map_err(io::Error::other)?;
                found.push(below.to_string_lossy().into_owned());
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Verifies RQ-VER-060, RQ-VER-061.
#[test]
fn writes_the_project_and_prints_each_refusal_then_the_counts() {
    let guard = scratch_folder("refusals").unwrap();
    let scratch = guard.path();
    let fixtures = scratch.join("fixtures");
    fs::create_dir(&fixtures).unwrap();
    fs::write(fixtures.join("a.fix"), b"").unwrap();
    fs::write(fixtures.join("b.txt"), b"").unwrap();
    let cases = scratch.join("cases");
    let output = write_cases(&fixtures, &cases).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "refused a.fix: VMSerializationFixture has no metadata\n\
         refused b.txt: its name does not end in .fix, as every vector's does\n\
         vectors: 2\ncases: 0\nrefused: 2\n"
    );
    assert_eq!(
        files_below(&cases).unwrap(),
        ["antt-project.json", "src/Lib.antt"]
    );
    let project = fs::read_to_string(cases.join("antt-project.json")).unwrap();
    assert_eq!(project, vectors::PROJECT_FILE);
    let root = fs::read_to_string(cases.join("src/Lib.antt")).unwrap();
    assert_eq!(root, vectors::root_module(&[]));
}

/// Verifies RQ-VER-061.
#[test]
fn refuses_a_folder_that_exists_and_leaves_it_as_it_was() {
    let guard = scratch_folder("exists").unwrap();
    let scratch = guard.path();
    fs::write(scratch.join("kept"), b"kept").unwrap();
    let output = write_cases(scratch, scratch).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).ends_with("exists already; the cases are written only into a new folder\n"),
        "{}",
        stderr(&output)
    );
    assert_eq!(fs::read(scratch.join("kept")).unwrap(), b"kept");
    assert_eq!(files_below(scratch).unwrap(), ["kept"]);
}

/// Verifies RQ-VER-061.
#[test]
fn refuses_a_folder_inside_a_repository_and_makes_nothing() {
    let guard = scratch_folder("repository").unwrap();
    let scratch = guard.path();
    fs::create_dir_all(scratch.join("repository/.git")).unwrap();
    fs::create_dir(scratch.join("repository/deeper")).unwrap();
    let cases = scratch.join("repository/deeper/cases");
    let output = write_cases(scratch, &cases).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("lies inside the git repository at "),
        "{}",
        stderr(&output)
    );
    assert!(stderr(&output).contains("written only outside every repository"));
    assert!(!cases.exists());
    let file_dot_git = scratch.join("file-repository");
    fs::create_dir(&file_dot_git).unwrap();
    fs::write(file_dot_git.join(".git"), b"gitdir: elsewhere\n").unwrap();
    let output = write_cases(scratch, &file_dot_git.join("cases")).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(!file_dot_git.join("cases").exists());
}

/// Verifies RQ-VER-061.
#[test]
fn refuses_a_path_that_names_no_new_folder_or_a_missing_parent() {
    let guard = scratch_folder("paths").unwrap();
    let scratch = guard.path();
    for folder in [scratch.join(".."), scratch.join("a/../b")] {
        let output = write_cases(scratch, &folder).unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(
            stderr(&output).contains("names no new folder"),
            "{}",
            stderr(&output)
        );
    }
    let output = write_cases(scratch, &scratch.join("absent/cases")).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("cannot reach the folder above "));
}

/// Verifies RQ-VER-061.
#[test]
fn makes_no_folder_when_the_vectors_cannot_be_listed() {
    let guard = scratch_folder("unlisted").unwrap();
    let scratch = guard.path();
    let cases = scratch.join("cases");
    let output = write_cases(&scratch.join("absent"), &cases).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("write-cases: cannot list "));
    assert!(!cases.exists());
    let usage = Command::new(WRITE_CASES).arg(scratch).output().unwrap();
    assert_eq!(usage.status.code(), Some(1));
    assert!(stderr(&usage).starts_with("write-cases: usage: write-cases "));
}

#[test]
#[ignore = "reads the pinned vectors, which verify/vectors/fetch places in RATTLE_SVM_VECTORS"]
fn writes_one_module_for_each_pinned_vector_with_the_declarations_that_the_reader_counts() {
    let vectors = std::env::var_os("RATTLE_SVM_VECTORS")
        .expect("RATTLE_SVM_VECTORS names the folder that verify/vectors/fetch filled");
    let fixtures = Path::new(&vectors).join("test-vectors/stable/vm_serialization/fixtures");
    let guard = scratch_folder("pinned").unwrap();
    let scratch = guard.path();
    let cases = scratch.join("cases");
    let output = write_cases(&fixtures, &cases).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "vectors: 1000\ncases: 1000\nrefused: 0\n"
    );
    let counted = Command::new(READ_VECTORS)
        .arg("--declarations")
        .arg(&fixtures)
        .output()
        .unwrap();
    let counted: BTreeMap<String, (usize, Vec<String>)> = String::from_utf8(counted.stdout)
        .unwrap()
        .lines()
        .map(|line| {
            let mut words = line.split(' ');
            let module = words.next().unwrap().to_owned();
            let count = words.next().unwrap().parse().unwrap();
            (module, (count, words.map(str::to_owned).collect()))
        })
        .collect();
    assert_eq!(counted.len(), 1000);
    let root = fs::read_to_string(cases.join("src/Lib.antt")).unwrap();
    assert_eq!(
        root.lines()
            .filter(|line| line.starts_with("pub mod "))
            .count(),
        1000
    );
    for (module, (count, claims)) in &counted {
        assert!(root.contains(&format!("\npub mod {module}\n")), "{module}");
        let text = fs::read_to_string(cases.join(format!("src/{module}.antt"))).unwrap();
        let declared: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("abbrev pub ") || line.starts_with("pub "))
            .collect();
        assert_eq!(declared.len(), *count, "{module}");
        let written: Vec<&str> = declared
            .iter()
            .filter_map(|line| Some(line.strip_prefix("pub ")?.split_once(" : ")?.0))
            .collect();
        assert_eq!(written, *claims, "{module}");
    }
    assert_eq!(files_below(&cases).unwrap().len(), 1002);
}
