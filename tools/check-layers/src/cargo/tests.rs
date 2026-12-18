use super::*;
use crate::toml::read_strings;

fn judged(text: &str) -> Vec<(String, usize)> {
    let entries = read_strings(text).unwrap();
    imported_paths(&entries)
        .into_iter()
        .map(|entry| (judged_part(entry).to_owned(), entry.line.get()))
        .collect()
}

/// Verifies RQ-VER-003.
#[test]
fn finds_every_kind_of_path_that_names_code() {
    let text = "[package]\nbuild = \"../m/build.rs\"\n[workspace]\nmembers = [\"check\", \"crates/*\"]\n[workspace.dependencies]\nw = { path = \"w\" }\n[dependencies]\na = { path = \"../a\" }\n[dev-dependencies]\nb = { path = \"../b\" }\n[build-dependencies]\nc = { path = \"../c\" }\n[target.'cfg(unix)'.dependencies]\nd = { path = \"../d\" }\n[patch.crates-io]\ne = { path = \"../e\" }\n[replace]\n\"f:1.0.0\" = { path = \"../f\" }\n[lib]\npath = \"../g/lib.rs\"\n[[bin]]\npath = \"../h/main.rs\"\n[[test]]\npath = \"../i.rs\"\n[[example]]\npath = \"../j.rs\"\n[[bench]]\npath = \"../k.rs\"\n";
    let paths: Vec<String> = judged(text).into_iter().map(|(path, _)| path).collect();
    assert_eq!(
        paths,
        [
            "../m/build.rs",
            "check",
            "crates/",
            "w",
            "../a",
            "../b",
            "../c",
            "../d",
            "../e",
            "../f",
            "../g/lib.rs",
            "../h/main.rs",
            "../i.rs",
            "../j.rs",
            "../k.rs"
        ]
    );
}

/// Verifies RQ-VER-003.
#[test]
fn ignores_strings_that_name_no_code() {
    let text = "[package]\nname = \"a\"\nbuild = false\n[dependencies]\nserde = \"1\"\nx = { version = \"1\", git = \"https://example.invalid/x\" }\n[workspace]\nexclude = [\"old\"]\n";
    assert_eq!(judged(text), Vec::<(String, usize)>::new());
}
