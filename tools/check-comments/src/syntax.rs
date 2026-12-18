//! Which comment syntax a tracked file uses, read from its name and, for a script, its first line.

use crate::lex::{HashStyle, Lexed, lex_antt, lex_clike, lex_hash, lex_markdown};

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
            None if is_shell_script(text) => Self::Hash(HashStyle::Shell),
            Some(_) | None => Self::Plain,
        }
    }

    /// The comments of a file.
    pub(crate) fn lex(self, text: &str) -> Lexed {
        match self {
            Self::CLike => lex_clike(text),
            Self::Hash(style) => lex_hash(text, style),
            Self::Antt => lex_antt(text),
            Self::Markdown => lex_markdown(text),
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

#[cfg(test)]
mod tests;
