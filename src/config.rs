// =============================================================================
// EH3D-DESIGN-HISTORY - src/config.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of the library. Every tuned value is a line of the settings file; a missing line keeps the conservative default.

use crate::error::HistoryError;

/// The settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The most bytes a history file may have.
    pub max_file_bytes: u64,
    /// The most operations a history may hold.
    pub max_entries: usize,
    /// The most bytes of the audit log of a project that are read.
    pub max_audit_bytes: u64,
    /// The kind of operation that deletes an object (a reference to the object after it is reported).
    pub delete_kind: String,
    /// The kind of operation that creates an object (it makes a deleted identity valid again).
    pub create_kind: String,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            max_file_bytes: 64 * 1024 * 1024,
            max_entries: 1_000_000,
            max_audit_bytes: 16 * 1024 * 1024,
            delete_kind: "object-deleted".into(),
            create_kind: "object-created".into(),
        }
    }
}

fn kind_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

impl Config {
    /// Parse a settings file (`key = value` lines, `#` comments).
    pub fn parse(text: &str) -> Result<Config, HistoryError> {
        let mut config = Config::default();
        let mut kinds_line = 0;
        // the byte order mark that some editors of Windows put at the start of a UTF-8 file is not part of the text
        for (index, raw) in text
            .strip_prefix('\u{feff}')
            .unwrap_or(text)
            .lines()
            .enumerate()
        {
            let line = index + 1;
            let raw = raw.trim();
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let (key, value) = raw
                .split_once('=')
                .ok_or(HistoryError::ConfigSyntax { line })?;
            let (key, value) = (key.trim(), value.trim());
            let bad = || HistoryError::ConfigBadValue {
                line,
                key: key.to_string(),
            };
            match key {
                "max_file_bytes" => {
                    let n: u64 = value.parse().map_err(|_| bad())?;
                    if n == 0 {
                        return Err(bad());
                    }
                    config.max_file_bytes = n;
                }
                "max_entries" => {
                    let n: usize = value.parse().map_err(|_| bad())?;
                    if n == 0 {
                        return Err(bad());
                    }
                    config.max_entries = n;
                }
                "max_audit_bytes" => {
                    let n: u64 = value.parse().map_err(|_| bad())?;
                    if n == 0 {
                        return Err(bad());
                    }
                    config.max_audit_bytes = n;
                }
                "delete_kind" => {
                    if !kind_name(value) {
                        return Err(bad());
                    }
                    config.delete_kind = value.to_string();
                    kinds_line = line;
                }
                "create_kind" => {
                    if !kind_name(value) {
                        return Err(bad());
                    }
                    config.create_kind = value.to_string();
                    kinds_line = line;
                }
                _ => {
                    return Err(HistoryError::ConfigUnknownKey {
                        line,
                        key: key.to_string(),
                    })
                }
            }
        }
        // one kind cannot both create and delete: every object would be deleted and created by the same operation
        if config.create_kind == config.delete_kind {
            return Err(HistoryError::ConfigBadValue {
                line: kinds_line,
                key: "create_kind".into(),
            });
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_name_the_kinds_of_creation_and_deletion() {
        let c = Config::parse("").unwrap();
        assert_eq!(c.delete_kind, "object-deleted");
        assert_eq!(c.create_kind, "object-created");
    }

    #[test]
    fn one_kind_cannot_create_and_delete_but_the_two_can_be_swapped() {
        assert!(matches!(
            Config::parse("# c\ncreate_kind = part-removed\ndelete_kind = part-removed\n"),
            Err(HistoryError::ConfigBadValue { line: 3, .. })
        ));
        // the default of the other one is the same name
        assert!(matches!(
            Config::parse("delete_kind = object-created\n"),
            Err(HistoryError::ConfigBadValue { line: 1, .. })
        ));
        let c =
            Config::parse("delete_kind = object-created\ncreate_kind = object-deleted\n").unwrap();
        assert_eq!(
            (c.delete_kind.as_str(), c.create_kind.as_str()),
            ("object-created", "object-deleted")
        );
    }

    #[test]
    fn lines_change_values_and_bad_lines_are_refused() {
        let c = Config::parse("# c\ndelete_kind = part-removed\nmax_entries = 10\n").unwrap();
        assert_eq!(
            (c.delete_kind.as_str(), c.max_entries),
            ("part-removed", 10)
        );
        assert!(matches!(
            Config::parse("x\n"),
            Err(HistoryError::ConfigSyntax { line: 1 })
        ));
        assert!(matches!(
            Config::parse("a = 1\n"),
            Err(HistoryError::ConfigUnknownKey { line: 1, .. })
        ));
        for bad in [
            "delete_kind = Bad Kind\n",
            "create_kind =\n",
            "max_entries = 0\n",
            "max_file_bytes = 0\n",
        ] {
            assert!(
                matches!(
                    Config::parse(bad),
                    Err(HistoryError::ConfigBadValue { line: 1, .. })
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn a_byte_order_mark_and_windows_line_ends_of_a_settings_file_are_read() {
        let c = Config::parse("\u{feff}max_entries = 7\r\ndelete_kind = gone\r\n").unwrap();
        assert_eq!(c.max_entries, 7);
        assert_eq!(c.delete_kind, "gone");
        assert_eq!(Config::parse("\u{feff}").unwrap(), Config::default());
        assert!(Config::parse("max_entries = 7\n\u{feff}max_entries = 8\n").is_err());
    }

    #[test]
    fn the_numbers_and_the_kinds_of_the_settings_are_read_as_written() {
        assert_eq!(
            Config::parse("max_file_bytes = 1\n")
                .unwrap()
                .max_file_bytes,
            1
        );
        for bad in [
            "max_file_bytes = -1\n",
            "max_file_bytes = 1e3\n",
            "max_file_bytes = 18446744073709551616\n",
            "max_entries = 1.5\n",
            "max_entries = \n",
            "delete_kind = Gone\n",
            "delete_kind = gone now\n",
            "create_kind = made_it\n",
            "create_kind = \n",
            "= 1\n",
        ] {
            assert!(Config::parse(bad).is_err(), "{bad:?}");
        }
        assert_eq!(
            Config::parse("create_kind = a-1\n").unwrap().create_kind,
            "a-1"
        );
    }
}
