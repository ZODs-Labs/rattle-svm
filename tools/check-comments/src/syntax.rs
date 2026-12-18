//! Which comment syntax a tracked file uses, read from its name and, for a script, its first line.

use crate::lex::{HashStyle, Lexed, lex_antt, lex_clike, lex_hash, lex_markdown, lex_prose};

/// The comment syntax of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Syntax {
    /// Rust and Rattle.
    CLike,
    /// `#` comments, in one of their families.
    Hash(HashStyle),
    /// `AnTT`.
    Antt,
    /// Markdown.
    Markdown,
    /// A patch: only the prose above its first `diff --git` is judged, as a comment.
    Patch,
    /// A file whose comments this check cannot read: only its ticket IDs are judged.
    Plain,
}

/// Shells whose scripts may have no extension, named by their first line.
const SHELLS: [&str; 5] = ["sh", "bash", "dash", "ksh", "zsh"];

impl Syntax {
    /// The syntax of the file at `path` whose text is `text`.
    pub(crate) fn of(path: &str, text: &str) -> Self {
        let name = path.rsplit('/').next().unwrap_or(path);
        match name {
            "Cargo.lock" => return Self::Hash(HashStyle::Toml),
            "BUILD" | "BUILD.bazel" | "WORKSPACE" | "WORKSPACE.bazel" | "MODULE.bazel"
            | ".bazelrc" => return Self::Hash(HashStyle::Starlark),
            "Dockerfile" | "Containerfile" => return Self::Hash(HashStyle::Container),
            _ => {}
        }
        match name.rsplit_once('.').map(|(_, extension)| extension) {
            Some("rs" | "rt") => Self::CLike,
            Some("sh" | "bash") => Self::Hash(HashStyle::Shell),
            Some("toml") => Self::Hash(HashStyle::Toml),
            Some("yml" | "yaml") => Self::Hash(HashStyle::Yaml),
            Some("bzl") => Self::Hash(HashStyle::Starlark),
            Some("Dockerfile" | "dockerfile") => Self::Hash(HashStyle::Container),
            Some("antt") => Self::Antt,
            Some("md") => Self::Markdown,
            Some("patch") => Self::Patch,
            None if is_shell_script(text) => Self::Hash(HashStyle::Shell),
            Some(_) | None => Self::Plain,
        }
    }

    /// The part of `text` that is judged: all of it, or a patch's header.
    pub(crate) fn judged_part(self, text: &str) -> &str {
        match self {
            Self::Patch => patch_header(text),
            Self::CLike | Self::Hash(_) | Self::Antt | Self::Markdown | Self::Plain => text,
        }
    }

    /// The comments of the judged part of a file.
    pub(crate) fn lex(self, judged: &str) -> Lexed {
        match self {
            Self::CLike => lex_clike(judged),
            Self::Hash(style) => lex_hash(judged, style),
            Self::Antt => lex_antt(judged),
            Self::Markdown => lex_markdown(judged),
            Self::Patch => lex_prose(judged),
            Self::Plain => Lexed::default(),
        }
    }
}

/// Whether a first line such as `#!/bin/sh` or `#!/usr/bin/env bash` names a shell.
fn is_shell_script(text: &str) -> bool {
    let Some(command) = text.lines().next().and_then(|line| line.strip_prefix("#!")) else {
        return false;
    };
    let mut words = command.split_whitespace();
    let program = words.next().map(base_name);
    let interpreter = if program == Some("env") {
        words.find(|word| !word.starts_with('-')).map(base_name)
    } else {
        program
    };
    interpreter.is_some_and(|name| SHELLS.contains(&name))
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn patch_header(text: &str) -> &str {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("diff --git") {
            return &text[..at];
        }
        at += line.len();
    }
    text
}

#[cfg(test)]
mod tests;
