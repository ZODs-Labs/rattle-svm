//! The JSON that S5 lines are written in: no numbers, no null, and one written form for every value.

/// A JSON value of the kinds that S5 uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A string.
    Text(String),
    /// `true` or `false`.
    Boolean(bool),
    /// A list of values.
    List(Vec<Value>),
    /// An object, its members in order.
    Object(Vec<Member>),
}

/// One member of an object, in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The member's name.
    pub name: String,
    /// Its value.
    pub value: Value,
}

/// Writes `value` in its one written form: no whitespace, and only the escapes S5 allows.
#[must_use]
pub fn render(value: &Value) -> String {
    match value {
        Value::Text(text) => quote(text),
        Value::Boolean(boolean) => boolean.to_string(),
        Value::List(items) => format!(
            "[{}]",
            items.iter().map(render).collect::<Vec<_>>().join(",")
        ),
        Value::Object(members) => {
            let members: Vec<String> = members
                .iter()
                .map(|member| format!("{}:{}", quote(&member.name), render(&member.value)))
                .collect();
            format!("{{{}}}", members.join(","))
        }
    }
}

fn quote(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\u{08}' => quoted.push_str("\\b"),
            '\t' => quoted.push_str("\\t"),
            '\n' => quoted.push_str("\\n"),
            '\u{0c}' => quoted.push_str("\\f"),
            '\r' => quoted.push_str("\\r"),
            '\u{00}'..='\u{1f}' => quoted.push_str(&escape_control(character)),
            _ => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

fn escape_control(character: char) -> String {
    format!("\\u{:04x}", u32::from(character))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Value {
        Value::Text(value.to_owned())
    }

    fn member(name: &str, value: Value) -> Member {
        Member {
            name: name.to_owned(),
            value,
        }
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn strings_escape_only_what_the_trace_format_names() {
        let every_kind = "\"\\\u{08}\t\n\u{0c}\r\u{00}\u{1f}/\u{7f}é\u{1F600}";
        let expected = r#""\"\\\b\t\n\f\r\u0000\u001f/"#.to_owned() + "\u{7f}é\u{1F600}\"";
        assert_eq!(render(&text(every_kind)), expected);
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn values_render_without_whitespace_in_member_order() {
        let value = Value::Object(vec![
            member("kind", text("x")),
            member(
                "a",
                Value::List(vec![
                    Value::Boolean(true),
                    Value::Boolean(false),
                    Value::List(vec![]),
                ]),
            ),
            member("b", Value::Object(vec![])),
        ]);
        assert_eq!(render(&value), r#"{"kind":"x","a":[true,false,[]],"b":{}}"#);
    }
}
