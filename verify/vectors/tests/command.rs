//! Runs `read-vectors` as a user would, and checks what it prints and how it exits.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const READ_VECTORS: &str = env!("CARGO_BIN_EXE_read-vectors");
const GOLDEN: &str = "tests/golden/stable-vm-serialization.txt";
const MOST_VECTOR_BYTES: u64 = 64 * 1024 * 1024;

fn scratch_folder(test: &str) -> io::Result<PathBuf> {
    let folder = std::env::temp_dir().join(format!("read-vectors-{test}-{}", std::process::id()));
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

fn read_vectors(arguments: &[&Path]) -> io::Result<Output> {
    Command::new(READ_VECTORS)
        .args(arguments)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
}

#[test]
#[ignore = "reads the pinned vectors, which verify/vectors/fetch places in RATTLE_SVM_VECTORS"]
fn prints_the_golden_counts_of_the_pinned_serialization_vectors() {
    let vectors = std::env::var_os("RATTLE_SVM_VECTORS")
        .expect("RATTLE_SVM_VECTORS names the folder that verify/vectors/fetch filled");
    let folder = Path::new(&vectors).join("test-vectors/stable/vm_serialization/fixtures");
    let output = read_vectors(&[&folder]).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let golden = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN)).unwrap();
    assert_eq!(String::from_utf8(output.stdout).unwrap(), golden);
}

/// Verifies RQ-VER-025.
#[test]
fn refuses_each_entry_that_is_not_a_vector_and_says_why() {
    let folder = scratch_folder("entries").unwrap();
    fs::write(folder.join("a.txt"), b"").unwrap();
    fs::create_dir(folder.join("b.fix")).unwrap();
    std::os::unix::fs::symlink(folder.join("a.txt"), folder.join("c.fix")).unwrap();
    fs::write(folder.join("d.fix"), [0xff]).unwrap();
    fs::write(folder.join("e.fix"), b"").unwrap();
    fs::File::create(folder.join("f.fix"))
        .unwrap()
        .set_len(MOST_VECTOR_BYTES + 1)
        .unwrap();
    let output = read_vectors(&[&folder]).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = String::from_utf8(output.stdout).unwrap();
    let refusals: Vec<&str> = report.lines().take(7).collect();
    assert_eq!(
        refusals,
        [
            "refused a.txt: its name does not end in .fix, as every vector's does",
            "refused b.fix: not a regular file; a vector is a file, never a folder or a link",
            "refused c.fix: not a regular file; a vector is a file, never a folder or a link",
            "refused d.fix: not Protobuf: the bytes end before the field or varint at byte 0 is complete",
            "refused e.fix: VMSerializationFixture has no metadata",
            "refused f.fix: 67108865 bytes, more than the 67108864 a vector may have",
            "vectors: 6",
        ]
    );
    assert!(report.contains("\nread: 0\nrefused: 6\n"));
    assert!(report.contains("\nrefused as not a regular file: 2\n"));
}

/// Verifies RQ-VER-025.
#[test]
fn refuses_a_name_that_no_case_module_can_have_before_reading_it() {
    let folder = scratch_folder("names").unwrap();
    fs::write(folder.join("a.b.fix"), b"").unwrap();
    fs::write(folder.join("ok_1.fix"), b"").unwrap();
    let output = read_vectors(&[&folder]).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    let report = String::from_utf8(output.stdout).unwrap();
    let refusals: Vec<&str> = report.lines().take(2).collect();
    assert_eq!(
        refusals,
        [
            "refused a.b.fix: its name, less .fix, holds a character other than ASCII letters, \
             digits and _, so no case module can be named for it",
            "refused ok_1.fix: VMSerializationFixture has no metadata",
        ]
    );
    assert!(report.contains("\nrefused as a name that no case module can have: 1\n"));
}

/// Verifies RQ-VER-060.
#[test]
fn lists_no_declarations_for_a_vector_that_it_refuses() {
    let folder = scratch_folder("declarations").unwrap();
    fs::write(folder.join("a.fix"), b"").unwrap();
    let output = Command::new(READ_VECTORS)
        .arg("--declarations")
        .arg(&folder)
        .output()
        .unwrap();
    fs::remove_dir_all(&folder).unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
    let unknown = Command::new(READ_VECTORS)
        .args(["--other", "folder"])
        .output()
        .unwrap();
    assert_eq!(unknown.status.code(), Some(1));
}

/// Verifies RQ-VER-025.
#[test]
fn prints_counts_of_zero_for_an_empty_folder() {
    let folder = scratch_folder("empty").unwrap();
    let output = read_vectors(&[&folder]).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    let report = String::from_utf8(output.stdout).unwrap();
    assert!(
        report.starts_with("vectors: 0\nread: 0\nrefused: 0\n"),
        "{report}"
    );
    assert!(report.contains("\nlaid out as Agave's source says, with both flag rules: 0\n"));
}

/// Verifies RQ-VER-025.
#[test]
fn refuses_to_run_without_exactly_one_readable_folder() {
    let output = read_vectors(&[]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        message,
        "read-vectors: usage: read-vectors [--declarations] <folder of serialization vectors>\n"
    );
    let missing = Path::new("no-such-folder");
    let output = read_vectors(&[missing]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("read-vectors: cannot list no-such-folder: ")
    );
}
