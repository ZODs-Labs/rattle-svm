//! Comments in Markdown: `<!-- -->`, outside fenced code blocks and inline code spans.

use check::LineNumber;

use super::{Kind, Lexed};

/// The comments of a Markdown file.
pub(crate) fn lex_markdown(text: &str) -> Lexed {
    let mut lexed = Lexed::default();
    let mut fence: Option<Fence> = None;
    let mut is_in_comment = false;
    for (index, line_text) in text.lines().enumerate() {
        let line = LineNumber::at_index(index);
        if !is_in_comment {
            if let Some(open) = &fence {
                if open.is_closed_by(line_text) {
                    fence = None;
                }
                lexed.code(line, line);
                continue;
            }
            if let Some(opened) = Fence::opened_by(line_text) {
                fence = Some(opened);
                lexed.code(line, line);
                continue;
            }
        }
        is_in_comment = lex_line(&mut lexed, line, line_text, is_in_comment);
    }
    lexed
}

/// A fenced code block: its character, `` ` `` or `~`, and how many open it.
struct Fence {
    mark: char,
    width: usize,
}

impl Fence {
    fn opened_by(line: &str) -> Option<Self> {
        let trimmed = line.trim_start();
        let mark = trimmed.chars().next().filter(|&c| c == '`' || c == '~')?;
        let width = trimmed.chars().take_while(|&c| c == mark).count();
        (width >= 3).then_some(Self { mark, width })
    }

    fn is_closed_by(&self, line: &str) -> bool {
        let trimmed = line.trim();
        let width = trimmed.chars().take_while(|&c| c == self.mark).count();
        width >= self.width && width == trimmed.chars().count()
    }
}

/// Records the comments and code of one line, and returns whether a comment is still open at its end.
fn lex_line(lexed: &mut Lexed, line: LineNumber, text: &str, starts_in_comment: bool) -> bool {
    let mut rest = text;
    let mut is_in_comment = starts_in_comment;
    loop {
        if is_in_comment {
            let Some(end) = rest.find("-->") else {
                lexed.comment(line, Kind::Block, rest);
                return true;
            };
            lexed.comment(line, Kind::Block, &rest[..end]);
            rest = &rest[end + 3..];
            is_in_comment = false;
        } else {
            let (code, after) = split_at_comment(rest);
            if !code.trim().is_empty() {
                lexed.code(line, line);
            }
            let Some(after) = after else {
                return false;
            };
            rest = after;
            is_in_comment = true;
        }
    }
}

/// Splits a line at the first `<!--` outside an inline code span, into the text before it and the
/// text after it.
fn split_at_comment(text: &str) -> (&str, Option<&str>) {
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        if let Some(after) = rest.strip_prefix("<!--") {
            return (&text[..at], Some(after));
        }
        if rest.starts_with('`') {
            let ticks = rest.chars().take_while(|&c| c == '`').count();
            let marker = &rest[..ticks];
            at += ticks + rest[ticks..].find(marker).map_or(0, |close| close + ticks);
            continue;
        }
        at += rest.chars().next().map_or(1, char::len_utf8);
    }
    (text, None)
}

#[cfg(test)]
mod tests;
