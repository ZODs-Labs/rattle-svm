//! The scan for ticket IDs in any text.

use check::{Finding, LineNumber, Location};

use crate::scan::ticket_ids;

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

#[cfg(test)]
mod tests;
