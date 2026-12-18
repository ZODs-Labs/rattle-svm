//! Refuses, in comments, what the Comments section of the standard forbids, and ticket IDs in
//! any tracked text file.
//!
//! In a comment: a requirement ID, outside a `tests/` or `proofs/` folder and other than in a
//! `Verifies` doc line; the four markers of unfinished work; a date; a local path; commented-out
//! code in a line comment; and a run of more than three comment lines, save a leading licence
//! block. A doc comment is judged only for requirement IDs. A binary file is not judged.
//!
//! Checked by hand, because a machine cannot see it without false alarms: a comment that says
//! what the code does, history words such as "previously", and names of people. Heredoc bodies in
//! shell and block scalars in YAML are judged as if their `#` lines were comments.

mod lex;
mod rules;
mod scan;
mod syntax;

use check::Finding;

use syntax::Syntax;

/// The name this check reports under.
pub const CHECK: &str = "check-comments";

/// The findings on one tracked file, given its path from the repository's root and its content.
#[must_use]
pub fn judge_file(path: &str, contents: &[u8]) -> Vec<Finding> {
    if contents.contains(&0) {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(contents);
    let syntax = Syntax::of(path, &text);
    let judged = syntax.judged_part(&text);
    let mut findings = rules::judge_ticket_ids(path, judged);
    findings.extend(rules::judge_comments(path, &syntax.lex(judged)));
    findings
}

#[cfg(test)]
mod tests;
