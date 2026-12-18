use super::*;

/// Verifies RQ-VER-003.
#[test]
fn resolves_a_relative_path_from_a_folder() {
    assert_eq!(
        resolve("tools/check-layers", "../check"),
        Resolved::Inside("tools/check".to_owned())
    );
    assert_eq!(
        resolve("tools", "./check/./src/"),
        Resolved::Inside("tools/check/src".to_owned())
    );
    assert_eq!(resolve("", "spec"), Resolved::Inside("spec".to_owned()));
    assert_eq!(resolve("tools", ".."), Resolved::Inside(String::new()));
}

/// Verifies RQ-VER-003.
#[test]
fn reads_a_path_that_climbs_above_the_root_as_outside() {
    assert_eq!(resolve("tools", "../../rattle/logic"), Resolved::Outside);
    assert_eq!(resolve("", ".."), Resolved::Outside);
    assert_eq!(resolve("a", "../../a/spec"), Resolved::Outside);
}

/// Verifies RQ-VER-003, RQ-VER-044.
#[test]
fn reads_an_absolute_path_as_absolute() {
    assert_eq!(resolve("tools", "/opt/x"), Resolved::Absolute);
    assert_eq!(resolve("tools", "~/x"), Resolved::Absolute);
    assert_eq!(resolve("tools", "C:\\x"), Resolved::Absolute);
    assert_eq!(resolve("tools", "\\\\host\\x"), Resolved::Absolute);
}

/// Verifies RQ-VER-002.
#[test]
fn names_the_folder_and_file_of_a_path() {
    assert_eq!(folder_of("tools/check/Cargo.toml"), "tools/check");
    assert_eq!(folder_of("Cargo.toml"), "");
    assert_eq!(file_name("tools/check/Cargo.toml"), "Cargo.toml");
    assert_eq!(file_name("Cargo.toml"), "Cargo.toml");
}
