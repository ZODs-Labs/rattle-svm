//! Runs check-trusted over the files HEAD tracks in the repository that holds the current folder.

use std::process::ExitCode;

use check::git::Repository;
use check::tracked::read_tracked;
use check::{conclude, emit};
use check_trusted::{CHECK, judge, needs_text};

fn main() -> ExitCode {
    let judged = Repository::discover()
        .and_then(|repository| read_tracked(&repository, needs_text))
        .and_then(|files| judge(&files));
    emit(&conclude(CHECK, judged.into()))
}
