//! What an `AnTT` file assumes without proof: each `axiom` it declares and each hole it leaves.
//!
//! The text is read as `AnTT`'s lexer reads it, so that a word inside a comment or quoted text counts
//! for nothing: `--` begins a comment where nothing, a space or one of `( ) { } ⦃ ⦄ . ; , @ " »`
//! stands before it, `{-` opens a comment that nests, and `"` quotes text with `\` escapes
//! (Rattle's `antt/crates/antt-elab/src/token.rs`, `comment_at` and `word_kind`).

use check::LineNumber;

/// Characters that end a word, besides white space.
const DELIMITERS: [char; 12] = ['(', ')', '{', '}', '⦃', '⦄', '.', ';', ',', '@', '"', '«'];

/// Characters after which `--` begins a comment.
const BEFORE_A_COMMENT: [char; 12] = ['(', ')', '{', '}', '⦃', '⦄', '.', ';', ',', '@', '"', '»'];

/// One statement the file assumes, and the line it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Assumed {
    /// The line.
    pub(crate) line: LineNumber,
    /// The name of a declared axiom, or a hole as written, such as `?gap` or `{!`.
    pub(crate) entry: String,
    /// Whether it is an axiom rather than a hole.
    pub(crate) is_axiom: bool,
}

/// Every axiom declaration and every hole in the code of `text`, in the order of their lines.
pub(crate) fn assumed(text: &str) -> Vec<Assumed> {
    let code = blank_comments_and_texts(text);
    let words: Vec<(LineNumber, &str)> = code
        .lines()
        .enumerate()
        .flat_map(|(index, line)| {
            line.split(is_word_end)
                .filter(|word| !word.is_empty())
                .map(move |word| (LineNumber::at_index(index), word))
        })
        .collect();
    let probes = code.lines().enumerate().flat_map(|(index, line)| {
        line.match_indices("{!")
            .map(move |_| hole(LineNumber::at_index(index), "{!"))
    });
    let named_holes = (words.iter())
        .filter(|(_, word)| word.starts_with('?'))
        .map(|(line, word)| hole(*line, word));
    let axioms = (words.windows(2))
        .filter(|pair| pair[0].1 == "axiom")
        .map(|pair| Assumed {
            line: pair[0].0,
            entry: pair[1].1.to_owned(),
            is_axiom: true,
        });
    let mut found: Vec<Assumed> = probes.chain(named_holes).chain(axioms).collect();
    found.sort_by_key(|assumed| assumed.line);
    found
}

fn hole(line: LineNumber, entry: &str) -> Assumed {
    Assumed {
        line,
        entry: entry.to_owned(),
        is_axiom: false,
    }
}

fn is_word_end(c: char) -> bool {
    c.is_whitespace() || DELIMITERS.contains(&c) || c == '»'
}

/// `text` with every comment and every quoted text replaced by spaces, line breaks kept.
fn blank_comments_and_texts(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut code = String::with_capacity(text.len());
    let mut at = 0;
    while at < chars.len() {
        let end = match (chars[at], chars.get(at + 1).copied()) {
            ('{', Some('-')) => block_comment_end(&chars, at),
            ('-', Some('-')) if at == 0 || begins_a_comment(chars[at - 1]) => line_end(&chars, at),
            ('"', _) => quoted_end(&chars, at),
            ('«', _) => escaped_name_end(&chars, at),
            _ => {
                code.push(chars[at]);
                at += 1;
                continue;
            }
        };
        code.extend(
            chars[at..end]
                .iter()
                .map(|&c| if c == '\n' { '\n' } else { ' ' }),
        );
        at = end;
    }
    code
}

fn begins_a_comment(before: char) -> bool {
    before.is_whitespace() || BEFORE_A_COMMENT.contains(&before)
}

fn block_comment_end(chars: &[char], start: usize) -> usize {
    let (mut at, mut depth) = (start, 0usize);
    while at < chars.len() {
        match (chars[at], chars.get(at + 1).copied()) {
            ('{', Some('-')) => {
                depth += 1;
                at += 2;
            }
            ('-', Some('}')) => {
                depth -= 1;
                at += 2;
                if depth == 0 {
                    return at;
                }
            }
            _ => at += 1,
        }
    }
    chars.len()
}

fn line_end(chars: &[char], start: usize) -> usize {
    chars[start..]
        .iter()
        .position(|&c| c == '\n')
        .map_or(chars.len(), |offset| start + offset)
}

fn quoted_end(chars: &[char], start: usize) -> usize {
    let mut at = start + 1;
    while at < chars.len() {
        match chars[at] {
            '\\' => at += 2,
            '"' => return at + 1,
            _ => at += 1,
        }
    }
    chars.len()
}

fn escaped_name_end(chars: &[char], start: usize) -> usize {
    chars[start..]
        .iter()
        .position(|&c| c == '»')
        .map_or(chars.len(), |offset| start + offset + 1)
}

#[cfg(test)]
mod tests;
