use super::*;

/// Verifies RQ-VER-050.
#[test]
fn names_each_part_as_a_row_writes_it() {
    for part in Part::ALL {
        assert_eq!(Part::named(part.name()), Some(part));
    }
    assert_eq!(Part::named("logic"), Some(Part::Logic));
    assert_eq!(Part::named("MIR"), Some(Part::Mir));
    assert_eq!(Part::named("core"), Some(Part::Core));
    assert_eq!(Part::named("AnTT library"), Some(Part::AnttLibrary));
    for name in ["Logic", "mir", "std", "", "logic "] {
        assert_eq!(Part::named(name), None, "{name}");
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
