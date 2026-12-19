use super::*;

const HEADER: [&str; 2] = ["ID", "Name"];

fn rendered(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| f.render("check-trace")).collect()
}

/// Verifies RQ-VER-006.
#[test]
fn reads_the_body_rows_of_a_table_with_their_lines() {
    let text = "# Title\n\n| ID | Name |\n|---|---|\n| A | one |\n| B | two |\n\nAfter.\n";
    let (rows, findings) = read_rows("x.md", text, &HEADER);
    assert_eq!(findings, Vec::<Finding>::new());
    assert_eq!(
        rows,
        [
            Row {
                line: LineNumber::at_index(4),
                cells: vec!["A", "one"]
            },
            Row {
                line: LineNumber::at_index(5),
                cells: vec!["B", "two"]
            },
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn reads_an_empty_table_as_no_rows() {
    let (rows, findings) = read_rows("x.md", "| ID | Name |\n|---|---|\n", &HEADER);
    assert_eq!((rows.len(), findings.len()), (0, 0));
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_table_of_another_header() {
    let (rows, findings) = read_rows("x.md", "| ID | Title |\n|---|---|\n| A | one |\n", &HEADER);
    assert_eq!(rows.len(), 0);
    assert_eq!(
        rendered(&findings),
        [
            "x.md:1: check-trace: the table's header is not `| ID | Name |`. Use the columns the format names, in its order."
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_table_without_its_separator_row() {
    let (_, findings) = read_rows("x.md", "| ID | Name |\n| A | one |\n", &HEADER);
    assert_eq!(
        rendered(&findings),
        [
            "x.md:1: check-trace: the table has no separator row under its header. Add `|---|` cells under the header."
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn refuses_a_row_with_a_pipe_in_its_text() {
    let (rows, findings) = read_rows(
        "x.md",
        "| ID | Name |\n|---|---|\n| A | one | two |\n",
        &HEADER,
    );
    assert_eq!(rows.len(), 0);
    assert_eq!(
        rendered(&findings),
        [
            "x.md:3: check-trace: the row has 3 cells, not 2. Give every column one cell, and keep `|` out of the text."
        ]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn reads_no_table_inside_a_fenced_block_of_code() {
    let text = "```\n| ID | Title |\n|---|---|\n| A | one |\n```\n\n\
                ~~~md\n| X |\n```\n| Y |\n~~~\n\n\
                | ID | Name |\n|---|---|\n| B | two |\n";
    let (rows, findings) = read_rows("x.md", text, &HEADER);
    assert_eq!(findings, Vec::<Finding>::new());
    assert_eq!(
        rows,
        [Row {
            line: LineNumber::at_index(14),
            cells: vec!["B", "two"]
        }]
    );
}

/// Verifies RQ-VER-006.
#[test]
fn reads_no_table_inside_an_html_comment() {
    let text = "<!-- An example:\n| ID | Title |\n|---|---|\n| A | one |\n-->\n\
                <!-- | X | -->\n| ID | Name |\n|---|---|\n| B | two |\n";
    let (rows, findings) = read_rows("x.md", text, &HEADER);
    assert_eq!(findings, Vec::<Finding>::new());
    assert_eq!(
        rows,
        [Row {
            line: LineNumber::at_index(8),
            cells: vec!["B", "two"]
        }]
    );
}
