use super::*;
use crate::paths::has_extension;
use crate::sandbox::ThrowawayRepository;

/// Verifies RQ-VER-001.
#[test]
fn reads_the_text_of_the_files_a_check_reads_and_only_the_paths_of_the_others() {
    let sandbox = ThrowawayRepository::create("reads-tracked").unwrap();
    sandbox.write("docs/a.md", b"caf\xc3\xa9 \xff").unwrap();
    sandbox.write("tools/run", "not read").unwrap();
    sandbox.commit("first").unwrap();
    sandbox.write("loose.md", "untracked").unwrap();
    let repository = Repository::open(sandbox.root()).unwrap();
    let files = read_tracked(&repository, |path| has_extension(path, "md")).unwrap();
    assert_eq!(
        files,
        [
            Tracked {
                path: "docs/a.md".to_owned(),
                text: Some("caf\u{e9} \u{fffd}".to_owned()),
            },
            Tracked {
                path: "tools/run".to_owned(),
                text: None,
            },
        ]
    );
}

/// Verifies RQ-VER-001.
#[test]
fn gives_the_text_of_a_file_that_was_read_and_the_error_for_any_other() {
    let files = [
        Tracked {
            path: "docs/a.md".to_owned(),
            text: Some("text".to_owned()),
        },
        Tracked {
            path: "tools/run".to_owned(),
            text: None,
        },
    ];
    let missing = || CannotRun::new("the file is missing", "Add it");
    assert_eq!(text_of(&files, "docs/a.md", missing), Ok("text"));
    for path in ["tools/run", "docs/b.md"] {
        let error = text_of(&files, path, missing).unwrap_err();
        assert_eq!(error.problem(), "the file is missing", "{path}");
    }
}
