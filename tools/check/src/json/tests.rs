use super::*;

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

/// Verifies RQ-VER-004, RQ-VER-048.
#[test]
fn reads_objects_arrays_and_strings_with_the_line_of_each_key() {
    let json = read_json(
        "{\n  \"name\": \"x\",\n  \"list\": [\"a\", 1, true, null, -2.5e3],\n  \"inner\": {}\n}\n",
    )
    .unwrap();
    let Json::Object(members) = json else {
        panic!("not an object")
    };
    let keys: Vec<(&str, usize)> = members
        .iter()
        .map(|m| (m.key.as_str(), m.line.get()))
        .collect();
    assert_eq!(keys, [("name", 2), ("list", 3), ("inner", 4)]);
    assert_eq!(members[0].value, text("x"));
    assert_eq!(
        members[1].value,
        Json::Array(vec![
            text("a"),
            Json::Other,
            Json::Other,
            Json::Other,
            Json::Other
        ])
    );
    assert_eq!(members[2].value, Json::Object(Vec::new()));
}

/// Verifies RQ-VER-004, RQ-VER-048.
#[test]
fn reads_every_escape_including_a_surrogate_pair() {
    let json = read_json("\"\\\" \\\\ \\/ \\b \\f \\n \\r \\t \\u00e9 \\ud83d\\ude00\"").unwrap();
    assert_eq!(json, text("\" \\ / \u{8} \u{c} \n \r \t é 😀"));
}

/// Verifies RQ-VER-004, RQ-VER-048.
#[test]
fn refuses_text_that_is_not_json_and_says_where() {
    for (input, line, problem) in [
        ("{\n\"a\": \"b\",\n}", 3, "a key in quotes is expected here"),
        ("{\"a\" \"b\"}", 1, "`:` is expected here"),
        ("[1, 2", 1, "`]` is expected here"),
        ("\"open", 1, "a string is not closed"),
        ("\"a\nb\"", 2, "a string holds a control character"),
        ("\"\\x\"", 1, "a string holds an escape JSON does not have"),
        ("\"\\ud83d\"", 1, "a string holds half of a surrogate pair"),
        ("\"\\u12\"", 1, "a string holds a bad unicode escape"),
        ("{} {}", 1, "there is more after the document's value"),
        ("nope", 1, "`nope` is not a JSON value"),
        ("", 1, "a value is expected here"),
    ] {
        let error = read_json(input).unwrap_err();
        assert_eq!(
            (error.line.get(), error.problem.as_str()),
            (line, problem),
            "{input}"
        );
    }
}
