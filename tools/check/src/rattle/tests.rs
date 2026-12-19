use super::*;

/// Verifies RQ-VER-050.
#[test]
fn names_each_part_as_a_row_writes_it() {
    for part in Part::ALL {
        assert_eq!(Part::named(part.name()), Some(part));
    }
    for (name, part) in [
        ("logic", Part::Logic),
        ("MIR", Part::Mir),
        ("core", Part::Core),
        ("AnTT library", Part::AnttLibrary),
        ("bootstrap backend", Part::BootstrapBackend),
        ("bootstrap proof", Part::BootstrapProof),
    ] {
        assert_eq!(Part::named(name), Some(part), "{name}");
    }
    for name in [
        "Logic",
        "mir",
        "std",
        "",
        "logic ",
        "bootstrap",
        "Bootstrap proof",
        "bootstrap  backend",
    ] {
        assert_eq!(Part::named(name), None, "{name}");
    }
}

/// Verifies RQ-VER-050.
#[test]
fn the_bootstrap_backend_holds_itself_and_each_folder_its_project_mounts() {
    for path in [
        "/rattle/rattle/bootstrap/backend",
        "/rattle/rattle/compiler/backend/refinement/behavior",
        "/rattle/rattle/compiler/lemmas",
        "/rattle/rattle/logic/guarantees",
        "/rattle/rattle/logic/linux/calls",
        "/rattle/rattle/logic/semantics/denotation",
        "/rattle/rattle/logic/semantics/ieee",
        "/rattle/rattle/logic/semantics/integers",
        "/rattle/rattle/logic/semantics/language",
        "/rattle/rattle/logic/semantics/machine",
        "/rattle/antt/lib",
        "/rattle/antt/lib/native",
    ] {
        assert!(Part::BootstrapBackend.holds(path), "{path}");
    }
}

/// Verifies RQ-VER-050.
#[test]
fn the_bootstrap_backend_holds_neither_its_proof_nor_the_x86_model_nor_the_generated_mounts() {
    for path in [
        "/rattle/rattle/bootstrap/proof",
        "/rattle/rattle/bootstrap",
        "/rattle/rattle/bootstrap/backends",
        "/rattle/rattle/bootstrap/mounts",
        "/rattle/rattle/build/mounts/assembler",
        "/rattle/rattle/compiler/backend/refinement/model/source/x86",
        "/rattle/rattle/compiler/backend/refinement/threads",
        "/rattle/rattle/logic/linux/inputs",
        "/rattle/rattle/logic/semantics/memory",
        "/rattle/rattle/logic",
        "/rattle/rattle/antt/lib",
    ] {
        assert!(!Part::BootstrapBackend.holds(path), "{path}");
    }
}

/// Verifies RQ-VER-050.
#[test]
fn the_bootstrap_backend_holds_no_library_nested_in_a_folder_it_holds() {
    for path in [
        "/rattle/rattle/bootstrap/backend/src/Arithmetic",
        "/rattle/rattle/logic/guarantees/tests",
        "/rattle/rattle/logic/guarantees/typecheck",
        "/rattle/rattle/compiler/backend/refinement/behavior/tests",
        "/rattle/rattle/logic/semantics/language/tests",
        "/rattle/antt/lib/native-text",
    ] {
        assert!(!Part::BootstrapBackend.holds(path), "{path}");
    }
}

/// Verifies RQ-VER-050.
#[test]
fn the_bootstrap_proof_holds_the_backend_the_x86_model_and_each_folder_its_project_mounts() {
    for path in [
        "/rattle/rattle/bootstrap/proof",
        "/rattle/rattle/bootstrap/backend",
        "/rattle/rattle/compiler/backend/abi/tables/model",
        "/rattle/rattle/compiler/backend/refinement/behavior",
        "/rattle/rattle/compiler/backend/refinement/function",
        "/rattle/rattle/compiler/backend/refinement/instances",
        "/rattle/rattle/compiler/backend/refinement/model/source/x86",
        "/rattle/rattle/compiler/backend/refinement/model/source/x86-user",
        "/rattle/rattle/compiler/backend/refinement/threads",
        "/rattle/rattle/compiler/base/lists",
        "/rattle/rattle/compiler/lemmas",
        "/rattle/rattle/logic/guarantees",
        "/rattle/rattle/logic/linux/calls",
        "/rattle/rattle/logic/linux/inputs",
        "/rattle/rattle/logic/semantics/denotation",
        "/rattle/rattle/logic/semantics/ieee",
        "/rattle/rattle/logic/semantics/integers",
        "/rattle/rattle/logic/semantics/language",
        "/rattle/rattle/logic/semantics/machine",
        "/rattle/rattle/logic/semantics/memory",
        "/rattle/rattle/logic/semantics/trees",
        "/rattle/rattle/logic/sep",
        "/rattle/antt/lib",
        "/rattle/antt/lib/native",
    ] {
        assert!(Part::BootstrapProof.holds(path), "{path}");
    }
}

/// Verifies RQ-VER-050.
#[test]
fn the_bootstrap_proof_holds_no_other_folder_and_not_the_generated_mounts() {
    for path in [
        "/rattle/rattle/bootstrap",
        "/rattle/rattle/bootstrap/mounts",
        "/rattle/rattle/bootstrap/recheck",
        "/rattle/rattle/build/mounts/x86_processor",
        "/rattle/rattle/build/x86-model/x86",
        "/rattle/rattle/compiler/backend/refinement",
        "/rattle/rattle/compiler/backend/refinement/model/source",
        "/rattle/rattle/compiler/backend/refinement/model/source/x86-users",
        "/rattle/rattle/compiler/backend/layout/usable",
        "/rattle/rattle/logic/linux/table",
        "/rattle/rattle/logic/statements",
        "/rattle/x86-model/x86",
        "/rattle/antt/port",
    ] {
        assert!(!Part::BootstrapProof.holds(path), "{path}");
    }
}

/// Verifies RQ-VER-050.
#[test]
fn the_bootstrap_proof_holds_no_library_nested_in_a_folder_it_holds() {
    for path in [
        "/rattle/rattle/bootstrap/proof/src/Control",
        "/rattle/rattle/logic/guarantees/tests",
        "/rattle/rattle/logic/guarantees/typecheck",
        "/rattle/rattle/compiler/backend/refinement/behavior/tests",
        "/rattle/rattle/compiler/backend/refinement/function/tests",
        "/rattle/rattle/logic/semantics/memory/tests",
        "/rattle/antt/lib/reals",
    ] {
        assert!(!Part::BootstrapProof.holds(path), "{path}");
    }
}

/// Verifies RQ-VER-050.
#[test]
fn holds_its_folders_and_every_path_below_them() {
    let held = [
        (Part::Logic, "/rattle/rattle/logic"),
        (Part::Logic, "/rattle/rattle/logic/guarantees/"),
        (Part::Logic, "/rattle/antt/lib"),
        (Part::Logic, "/rattle/antt/lib/native"),
        (Part::Mir, "/rattle/rattle/logic/semantics/language"),
        (Part::Mir, "/rattle/rattle/compiler/mir/specs"),
        (Part::Mir, "/rattle/antt/lib"),
        (Part::Core, "/rattle/rattle/library/core/specs"),
        (Part::Core, "/rattle/antt/lib/native-text"),
        (Part::AnttLibrary, "/rattle/antt/lib"),
    ];
    for (part, path) in held {
        assert!(part.holds(path), "{part:?} {path}");
    }
}

/// Verifies RQ-VER-050.
#[test]
fn only_the_logic_holds_solanas_libraries_in_the_patched_copy() {
    for path in [
        "/rattle/rattle/logic/solana/signatures",
        "/rattle/rattle/logic/solana/signatures/",
    ] {
        assert!(Part::Logic.holds(path), "{path}");
        for part in Part::ALL.into_iter().filter(|part| *part != Part::Logic) {
            assert!(!part.holds(path), "{part:?} {path}");
        }
    }
    assert!(!Part::Logic.holds("/rattle/rattle/solana/signatures"));
    assert!(!Part::Logic.holds("/rattle/spec/solana/signatures"));
}

/// Verifies RQ-VER-050.
#[test]
fn holds_no_path_outside_its_folders() {
    let outside = [
        (Part::Mir, "/rattle/rattle/logic/statements"),
        (Part::Mir, "/rattle/rattle/compiler/mirror"),
        (Part::AnttLibrary, "/rattle/rattle/logic"),
        (Part::Logic, "/rattle/rattle/logical"),
        (Part::Logic, "/rattle/antt/library"),
        (Part::Logic, "/rattle/antt/port/seplogic"),
        (Part::Logic, "/rattle/rattle/antt/lib"),
        (Part::Logic, "/rattle/rattle"),
        (Part::Logic, "/rattle/"),
        (Part::Core, "/rattle/rattle/library/alloc"),
        (Part::Core, "/home/rattle/rattle/library/core"),
    ];
    for (part, path) in outside {
        assert!(!part.holds(path), "{part:?} {path}");
    }
}

/// Verifies RQ-VER-050.
#[test]
fn holds_no_path_that_climbs_with_two_dots() {
    assert!(!Part::Logic.holds("/rattle/rattle/logic/../../antt/mathlib"));
    assert!(!Part::AnttLibrary.holds("/rattle/antt/lib/../port"));
    assert!(!is_in_checkout("/rattle/../home/x"));
    assert!(is_in_checkout("/rattle/antt/lib"));
    assert!(!is_in_checkout("/rattle"));
    assert!(!is_in_checkout("/rattles/antt/lib"));
}
