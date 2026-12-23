// =============================================================================
// EH3D-DESIGN-HISTORY - src/error.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The typed errors of the library. Nothing panics on bad input: every refusal is one of these.

use crate::texts::{self, fill, Lang, Text};
use std::path::PathBuf;

/// Everything that can go wrong while reading a history file or a configuration.
#[derive(Debug, thiserror::Error)]
pub enum HistoryError {
    /// The configuration has a line that is not `key = value`.
    #[error("configuration line {line}: expected `key = value`")]
    ConfigSyntax {
        /// 1-based line number.
        line: usize,
    },
    /// The configuration names a key this version does not know.
    #[error("configuration line {line}: unknown key `{key}`")]
    ConfigUnknownKey {
        /// 1-based line number.
        line: usize,
        /// The key as written.
        key: String,
    },
    /// The configuration value cannot be used.
    #[error("configuration line {line}: bad value for `{key}`")]
    ConfigBadValue {
        /// 1-based line number.
        line: usize,
        /// The key as written.
        key: String,
    },
    /// The history file is not valid JSON of the expected shape.
    #[error("the history file cannot be read: {0}")]
    BadJson(String),
    /// An operation was added without a kind or without an object.
    #[error("an operation needs a kind and an object")]
    BadEntry,
    /// A bound of the configuration was exceeded.
    #[error("limit exceeded: {what}")]
    TooLarge {
        /// Which bound.
        what: &'static str,
    },
    /// A file could not be read.
    #[error("cannot read {path}: {source}")]
    Io {
        /// The path that failed (as given by the caller).
        path: PathBuf,
        /// The operating system error.
        #[source]
        source: std::io::Error,
    },
    /// A project (`.eh3d` or `.phoenixproj`) that cannot be read.
    #[error("{path} is not a project that can be read: {why}")]
    Project {
        /// The path, as given by the caller.
        path: PathBuf,
        /// Why, with the code of the suite when the file was refused.
        why: String,
    },
    /// A history with findings is not extended.
    #[error("the history has findings (see check), nothing is added to it")]
    Broken,
    /// A name for a state that is empty or already used.
    #[error("the state name `{0}` is empty or already used")]
    State(String),
    /// A state or a number of operation that is not in the history.
    #[error("no state or operation `{0}` in the history")]
    Point(String),
}

impl HistoryError {
    /// What is wrong, in a language. What the system or a reader says about a cause stays in its own words.
    pub fn message(&self, lang: Lang) -> String {
        let say = |text: &Text, values: &[&str]| fill(lang.pick(text), values);
        match self {
            HistoryError::ConfigSyntax { line } => {
                say(&texts::E_CONFIG_SYNTAX, &[&line.to_string()])
            }
            HistoryError::ConfigUnknownKey { line, key } => {
                say(&texts::E_CONFIG_KEY, &[&line.to_string(), key])
            }
            HistoryError::ConfigBadValue { line, key } => {
                say(&texts::E_CONFIG_VALUE, &[&line.to_string(), key])
            }
            HistoryError::BadJson(why) => say(&texts::E_JSON, &[why]),
            HistoryError::BadEntry => say(&texts::E_ENTRY, &[]),
            HistoryError::TooLarge { what } => say(&texts::E_TOO_LARGE, &[what]),
            HistoryError::Io { path, source } => say(
                &texts::E_IO,
                &[&path.display().to_string(), &source.to_string()],
            ),
            HistoryError::Project { path, why } => {
                say(&texts::E_PROJECT, &[&path.display().to_string(), why])
            }
            HistoryError::Broken => say(&texts::E_BROKEN, &[]),
            HistoryError::State(name) => say(&texts::E_STATE, &[name]),
            HistoryError::Point(point) => say(&texts::E_POINT, &[point]),
        }
    }
}
