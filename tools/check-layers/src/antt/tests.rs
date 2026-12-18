use super::*;

/// Verifies RQ-VER-004.
#[test]
fn reads_each_mount_with_its_line() {
    let text = "{\n  \"name\": \"P\",\n  \"mounts\": {\n    \"Spec\": \"../../spec/solana\",\n    \"std\": \"../../../rattle/antt/lib\"\n  },\n  \"native-extensions\": [\"nat\"]\n}\n";
    assert_eq!(
        read_paths(text).unwrap(),
        [
            ProjectPath {
                written: "../../spec/solana".to_owned(),
                line: LineNumber::at_index(3)
            },
            ProjectPath {
                written: "../../../rattle/antt/lib".to_owned(),
                line: LineNumber::at_index(4)
            },
        ]
    );
}

/// Verifies RQ-VER-004.
#[test]
fn refuses_a_project_file_without_mounts_or_with_mounts_that_are_not_paths() {
    let problem = |text: &str| read_paths(text).unwrap_err().problem;
    assert_eq!(problem("[]"), "the file is not a JSON object");
    assert_eq!(problem("{\"name\": \"P\"}"), "the file has no `mounts`");
    assert_eq!(
        problem("{\"mounts\": [\"a\"]}"),
        "`mounts` is not an object"
    );
    assert_eq!(
        problem("{\"mounts\": {\"A\": 1}}"),
        "the mount `A` is not a path in quotes"
    );
    assert_eq!(
        problem("{\"mounts\": {\"A\": [\"a\"]}}"),
        "the mount `A` is not a path in quotes"
    );
}
