//! The rules every comment meets, by its kind, and the scan for ticket IDs in any text.

use check::ids::{parse_verifies, requirement_mentions};
use check::paths::is_in_tests_or_proofs;
use check::{Finding, LineNumber, Location};

use crate::lex::{CommentLine, Kind, Lexed};
use crate::scan::{dates, is_code, local_paths, markers, ticket_ids};

/// The most lines a comment may run to.
const MOST_COMMENT_LINES: usize = 3;

/// The text that lets a leading comment block run longer: a licence notice.
const LICENCE_NOTICE: &str = "SPDX-License-Identifier";

/// The findings on the comments of the file at `path`.
pub(crate) fn judge_comments(path: &str, lexed: &Lexed) -> Vec<Finding> {
    let may_cite = is_in_tests_or_proofs(path);
    let mut findings = Vec::new();
    for comment in &lexed.comments {
        if !may_cite && parse_verifies(&comment.text).is_none() {
            findings.extend(cited_requirements(path, comment));
        }
        if comment.kind != Kind::Doc {
            findings.extend(forbidden_content(path, comment));
        }
        if comment.kind == Kind::Line && is_code(&comment.text) {
            findings.push(Finding::refusal(
                at(path, comment),
                "a comment holds commented-out code",
                "Delete it; the history keeps it",
            ));
        }
    }
    findings.extend(long_comments(path, lexed));
    findings
}

/// The findings on ticket IDs anywhere in the judged text of a file.
pub(crate) fn judge_ticket_ids(path: &str, text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for ticket in ticket_ids(line) {
            findings.push(Finding::refusal(
                Location::line(path, LineNumber::at_index(index)),
                format!("the file holds the ticket ID {ticket}"),
                "Describe the work by what it does instead",
            ));
        }
    }
    findings
}

fn cited_requirements(path: &str, comment: &CommentLine) -> Vec<Finding> {
    requirement_mentions(&comment.text)
        .into_iter()
        .map(|id| {
            Finding::refusal(
                at(path, comment),
                format!("a comment cites the requirement {id}"),
                "Cite requirements only in the doc line of a test or proof and in commit trailers",
            )
        })
        .collect()
}

fn forbidden_content(path: &str, comment: &CommentLine) -> Vec<Finding> {
    let text = &comment.text;
    let marked = markers(text).into_iter().map(|marker| {
        (
            format!("a comment holds the marker {marker}"),
            "Record a nonconformance instead",
        )
    });
    let dated = dates(text).into_iter().map(|date| {
        (
            format!("a comment holds the date {date}"),
            "Leave dates to the history",
        )
    });
    let local = local_paths(text).into_iter().map(|start| {
        (
            format!("a comment holds a local path, starting {start}"),
            "Name the file from the repository's root, or leave the path out",
        )
    });
    marked
        .chain(dated)
        .chain(local)
        .map(|(problem, remedy)| Finding::refusal(at(path, comment), problem, remedy))
        .collect()
}

/// A finding at the first line of each run of more than three lines that hold only a comment
/// that is not a doc comment, save a leading run that holds a licence notice.
fn long_comments(path: &str, lexed: &Lexed) -> Vec<Finding> {
    let first_code_line = lexed.code_lines.first().copied();
    let mut runs: Vec<Vec<&CommentLine>> = Vec::new();
    for comment in &lexed.comments {
        let counts = matches!(comment.kind, Kind::Line | Kind::Block)
            && !lexed.code_lines.contains(&comment.line);
        if !counts {
            continue;
        }
        match runs.last_mut() {
            Some(run)
                if run
                    .last()
                    .is_some_and(|last| comment.line.get() <= last.line.get() + 1) =>
            {
                run.push(comment);
            }
            _ => runs.push(vec![comment]),
        }
    }
    runs.into_iter()
        .filter_map(|run| {
            let first = run.first()?.line;
            let lines = run.last()?.line.get() - first.get() + 1;
            let is_leading = first_code_line.is_none_or(|code| first < code);
            let is_licence = is_leading && run.iter().any(|c| c.text.contains(LICENCE_NOTICE));
            (lines > MOST_COMMENT_LINES && !is_licence).then(|| {
                Finding::refusal(
                    Location::line(path, first),
                    format!("a comment runs {lines} lines, over {MOST_COMMENT_LINES}"),
                    "Shorten it, or move it to an ADR or to docs/ and name it there",
                )
            })
        })
        .collect()
}

fn at(path: &str, comment: &CommentLine) -> Location {
    Location::line(path, comment.line)
}

#[cfg(test)]
mod tests;
