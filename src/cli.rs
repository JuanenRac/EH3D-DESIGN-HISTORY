// =============================================================================
// EH3D-DESIGN-HISTORY - src/cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line. It is a thin layer: parsing the arguments and printing; the checks live in the other modules.
//!
//! Exit codes: 0 everything is as expected, 1 the history has findings or two histories differ, 2 the input or the arguments are unusable.

use crate::config::Config;
use crate::error::HistoryError;
use crate::history::History;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

const USAGE: &str = "\
eh3d-design-history [--config FILE] <command>

  check <history.json>                     verify the chain of operations, the states and the references to deleted objects
  log <history.json>                       print the operations, oldest first
  compare <a.json> <b.json>                print where two histories separate and what each did afterwards

Exit codes: 0 nothing found or equal, 1 findings or different, 2 unusable input.
";

fn read_text(path: &Path, limit: u64) -> Result<String, HistoryError> {
    let io = |source| HistoryError::Io {
        path: path.to_path_buf(),
        source,
    };
    let meta = fs::metadata(path).map_err(io)?;
    // a device or a pipe says it has no bytes and then never stops, so only a regular file is read
    if !meta.is_file() {
        return Err(io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "it is not a regular file",
        )));
    }
    if meta.len() > limit {
        return Err(HistoryError::TooLarge { what: "input file" });
    }
    // the limit holds also for a file that grows while it is read
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(limit.saturating_add(1)).read_to_end(&mut bytes))
        .map_err(io)?;
    if bytes.len() as u64 > limit {
        return Err(HistoryError::TooLarge { what: "input file" });
    }
    String::from_utf8(bytes).map_err(|_| {
        io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        ))
    })
}

/// A text of the file printed on one line: a control character (a line feed above all) becomes a space, so that a file cannot write lines of its own into the output.
/// A text from an input file, fit to print on one line: control characters and the Unicode line and paragraph separators become spaces.
/// Only what is printed goes through here; what is compared or hashed does not.
fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// Run the command line with the given arguments (without the program name). Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut checked = CheckedOut {
        inner: out,
        error: None,
    };
    let code = run_unchecked(args, &mut checked, err);
    match checked.finish() {
        Ok(()) => code,
        Err(error) => {
            let _ = writeln!(err, "error: the result could not be written: {error}");
            2
        }
    }
}

/// The output of the command line. It keeps the first error of a write and the flush at the end is checked, so a result cut short (a full disk, a
/// closed pipe) ends with the exit code 2 and is never taken for a whole one.
struct CheckedOut<'a> {
    inner: &'a mut dyn Write,
    error: Option<std::io::Error>,
}

impl CheckedOut<'_> {
    /// The first error of a write, or the error of the last flush.
    fn finish(mut self) -> std::io::Result<()> {
        match self.error.take() {
            Some(error) => Err(error),
            None => self.inner.flush(),
        }
    }

    fn keep<T>(&mut self, result: std::io::Result<T>) -> std::io::Result<T> {
        result.map_err(|error| {
            let kind = error.kind();
            self.error.get_or_insert(error);
            std::io::Error::from(kind)
        })
    }
}

impl Write for CheckedOut<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.error.is_some() {
            return Err(std::io::Error::other("an earlier write failed"));
        }
        let result = self.inner.write(buf);
        self.keep(result)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let result = self.inner.flush();
        self.keep(result)
    }
}

/// The command line itself; what it prints goes through [`CheckedOut`].
fn run_unchecked(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match dispatch(args, out) {
        Ok(code) => code,
        Err(None) => {
            let _ = err.write_all(USAGE.as_bytes());
            2
        }
        Err(Some(error)) => {
            let _ = writeln!(err, "error: {}", one_line(&error.to_string()));
            2
        }
    }
}

fn dispatch(args: &[String], out: &mut dyn Write) -> Result<i32, Option<HistoryError>> {
    let mut args = args.to_vec();
    let mut config = Config::default();
    if args.first().map(String::as_str) == Some("--config") {
        if args.len() < 3 {
            return Err(None);
        }
        config = Config::parse(&read_text(Path::new(&args[1]), 1024 * 1024).map_err(Some)?)
            .map_err(Some)?;
        args.drain(..2);
    }
    let load = |path: &String| -> Result<History, Option<HistoryError>> {
        let text = read_text(Path::new(path), config.max_file_bytes).map_err(Some)?;
        History::from_json(&text, &config).map_err(Some)
    };
    let rest: Vec<&str> = args.iter().map(String::as_str).collect();
    match rest.as_slice() {
        ["check", _] => {
            let history = load(&args[1])?;
            let findings = history.check(&config);
            for f in &findings {
                let place = match f.index {
                    Some(i) if f.seq != i as u64 + 1 => format!(" (position {})", i + 1),
                    _ => String::new(),
                };
                let _ = writeln!(
                    out,
                    "{} #{}{}: {}",
                    f.code.as_str(),
                    f.seq,
                    place,
                    one_line(&f.message)
                );
            }
            let _ = writeln!(
                out,
                "# {} operations, {} findings",
                history.entries.len(),
                findings.len()
            );
            Ok(if findings.is_empty() { 0 } else { 1 })
        }
        ["log", _] => {
            let history = load(&args[1])?;
            for e in &history.entries {
                let line = format!("{} {} {} {}", e.seq, e.kind, e.object, e.summary);
                let _ = writeln!(out, "{}", one_line(&line));
            }
            Ok(0)
        }
        ["compare", _, _] => {
            let (a, b) = (load(&args[1])?, load(&args[2])?);
            let d = a.compare(&b);
            let _ = writeln!(out, "common {}", d.common);
            for e in &d.only_a {
                let line = format!("only first: {} {} {}", e.seq, e.kind, e.object);
                let _ = writeln!(out, "{}", one_line(&line));
            }
            for e in &d.only_b {
                let line = format!("only second: {} {} {}", e.seq, e.kind, e.object);
                let _ = writeln!(out, "{}", one_line(&line));
            }
            for name in &d.states_differ {
                let _ = writeln!(out, "state differs: {}", one_line(name));
            }
            Ok(
                if d.only_a.is_empty() && d.only_b.is_empty() && d.states_differ.is_empty() {
                    0
                } else {
                    1
                },
            )
        }
        _ => Err(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(list: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    fn history(extra: bool) -> String {
        let mut h = History::default();
        h.append("object-created", "c1", "added R1", None, Some("10k"))
            .unwrap();
        h.append(
            "component-moved",
            "c1",
            "moved R1",
            Some("0,0"),
            Some("5,5"),
        )
        .unwrap();
        if extra {
            h.append("rule-altered", "r1", "wider clearance", None, None)
                .unwrap();
        }
        h.to_json().unwrap()
    }

    #[test]
    fn check_log_and_compare_exit_codes() {
        let work = tempfile::tempdir().unwrap();
        let a = work.path().join("a.json");
        let b = work.path().join("b.json");
        let broken = work.path().join("broken.json");
        fs::write(&a, history(false)).unwrap();
        fs::write(&b, history(true)).unwrap();
        fs::write(&broken, history(false).replace("5,5", "6,6")).unwrap();
        let (a, b, broken) = (
            a.to_str().unwrap(),
            b.to_str().unwrap(),
            broken.to_str().unwrap(),
        );
        assert_eq!(call(&["check", a]).0, 0);
        let (code, text, _) = call(&["check", broken]);
        assert_eq!(code, 1);
        assert!(text.contains("PHOENIX-DHIS-001"), "{text}");
        let (code, text, _) = call(&["log", a]);
        assert_eq!(code, 0);
        assert!(text.contains("component-moved"));
        assert_eq!(call(&["compare", a, a]).0, 0);
        let (code, text, _) = call(&["compare", a, b]);
        assert_eq!(code, 1);
        assert!(
            text.contains("common 2") && text.contains("only second: 3 rule-altered r1"),
            "{text}"
        );
    }

    #[test]
    fn two_histories_with_the_same_operations_but_different_states_are_not_the_same() {
        let mut a = History::default();
        a.append("create", "r1", "a rule", None, None).unwrap();
        let mut b = a.clone();
        let hash = a.entries[0].hash.clone();
        b.name_state("approved", &hash);
        let work = tempfile::tempdir().unwrap();
        let (pa, pb) = (work.path().join("a.json"), work.path().join("b.json"));
        fs::write(&pa, a.to_json().unwrap()).unwrap();
        fs::write(&pb, b.to_json().unwrap()).unwrap();
        let (code, text, _) = call(&["compare", pa.to_str().unwrap(), pb.to_str().unwrap()]);
        assert_eq!(code, 1, "{text}");
        assert!(text.contains("state differs: approved"), "{text}");
        assert_eq!(
            call(&["compare", pa.to_str().unwrap(), pa.to_str().unwrap()]).0,
            0
        );
    }

    #[test]
    fn bad_input_and_bad_arguments_exit_2() {
        let work = tempfile::tempdir().unwrap();
        let broken = work.path().join("broken.json");
        fs::write(&broken, "{").unwrap();
        let (code, _, err) = call(&["check", broken.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(err.contains("cannot be read"));
        assert_eq!(call(&[]).0, 2);
        assert_eq!(call(&["compare", "only-one.json"]).0, 2);
        assert_eq!(call(&["check", "no-such-file.json"]).0, 2);
        assert_eq!(call(&["--config", "x"]).0, 2);
    }

    #[test]
    fn a_settings_file_changes_the_kinds_of_creation_and_deletion() {
        let work = tempfile::tempdir().unwrap();
        let h = work.path().join("h.json");
        let cfg = work.path().join("c.cfg");
        let mut history = History::default();
        history
            .append("part-removed", "c1", "", None, None)
            .unwrap();
        history
            .append("component-moved", "c1", "", None, None)
            .unwrap();
        fs::write(&h, history.to_json().unwrap()).unwrap();
        fs::write(&cfg, "delete_kind = part-removed\n").unwrap();
        assert_eq!(call(&["check", h.to_str().unwrap()]).0, 0);
        let (code, text, _) = call(&[
            "--config",
            cfg.to_str().unwrap(),
            "check",
            h.to_str().unwrap(),
        ]);
        assert_eq!(code, 1);
        assert!(text.contains("PHOENIX-DHIS-004"), "{text}");
    }

    #[test]
    fn a_line_feed_in_the_file_cannot_write_a_line_of_its_own() {
        let work = tempfile::tempdir().unwrap();
        let path = work.path().join("h.json");
        let mut h = History::default();
        h.append(
            "component-moved",
            "c1",
            "moved\n2 object-deleted c1 forged",
            None,
            None,
        )
        .unwrap();
        let hash = h.entries[0].hash.clone();
        let mut named = h.clone();
        named.name_state("a\nonly second: 9 forged x", &hash);
        fs::write(&path, h.to_json().unwrap()).unwrap();
        let other = work.path().join("n.json");
        fs::write(&other, named.to_json().unwrap()).unwrap();
        let (path, other) = (path.to_str().unwrap(), other.to_str().unwrap());
        let (code, text, _) = call(&["log", path]);
        assert_eq!(code, 0);
        assert_eq!(text.lines().count(), 1, "{text}");
        let (code, text, _) = call(&["compare", path, other]);
        assert_eq!(code, 1);
        assert_eq!(text.lines().count(), 2, "{text}");
        assert!(
            !text.lines().any(|l| l.starts_with("only second:")),
            "{text}"
        );
    }

    #[test]
    fn names_read_from_the_input_cannot_start_a_line_of_their_own() {
        let work = tempfile::tempdir().unwrap();
        let file = |name: &str, text: &str| {
            let path = work.path().join(name);
            std::fs::write(&path, text).unwrap();
            path.to_string_lossy().into_owned()
        };
        let call = |list: &[&str]| {
            let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run(&args, &mut out, &mut err);
            let out = String::from_utf8(out).unwrap();
            let err = String::from_utf8(err).unwrap();
            for c in out.chars().chain(err.chars()) {
                assert!(
                    c == '\n' || !(c.is_control() || c == '\u{2028}' || c == '\u{2029}'),
                    "{c:?} in {out}{err}"
                );
            }
            (code, out, err)
        };
        let unknown = file("unknown.json", r#"{"x\nforged\u2028":1}"#);
        let (code, _, err) = call(&["check", &unknown]);
        assert_eq!(code, 2, "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.contains("forged"), "{err}");
    }

    #[test]
    fn a_settings_file_and_a_history_saved_with_a_byte_order_mark_are_read() {
        let work = tempfile::tempdir().unwrap();
        let file = work.path().join("a.json");
        let cfg = work.path().join("c.cfg");
        fs::write(&file, format!("\u{feff}{}", history(true))).unwrap();
        fs::write(&cfg, "\u{feff}max_entries = 100\n").unwrap();
        let (file, cfg) = (file.to_str().unwrap(), cfg.to_str().unwrap());
        assert_eq!(call(&["check", file]).0, 0);
        assert_eq!(call(&["--config", cfg, "check", file]).0, 0);
        assert_eq!(call(&["--config", cfg, "compare", file, file]).0, 0);
    }

    #[test]
    fn a_directory_and_a_file_that_is_not_text_exit_2_with_one_line() {
        let work = tempfile::tempdir().unwrap();
        let binary = work.path().join("binary.json");
        fs::write(&binary, [0xff_u8, 0xfe, 0x00, 0x7b]).unwrap();
        let folder = work.path().to_str().unwrap();
        let binary = binary.to_str().unwrap();
        for list in [
            vec!["check", folder],
            vec!["log", binary],
            vec!["compare", folder, binary],
            vec!["--config", binary, "check", binary],
            vec!["--config", folder, "log", binary],
        ] {
            let (code, out, err) = call(&list);
            assert_eq!(code, 2, "{list:?} {out}");
            assert!(err.starts_with("error: "), "{err}");
            assert_eq!(err.lines().count(), 1, "{err}");
        }
    }

    #[test]
    fn the_log_of_an_empty_history_is_empty_and_the_check_says_zero_operations() {
        let work = tempfile::tempdir().unwrap();
        let empty = work.path().join("empty.json");
        fs::write(&empty, "{}").unwrap();
        let empty = empty.to_str().unwrap();
        assert_eq!(call(&["log", empty]), (0, String::new(), String::new()));
        let (code, out, _) = call(&["check", empty]);
        assert_eq!((code, out.as_str()), (0, "# 0 operations, 0 findings\n"));
        assert_eq!(call(&["compare", empty, empty]).1, "common 0\n");
    }
}

#[cfg(test)]
mod output_and_input_tests {
    use super::*;

    /// A writer whose writes fail, as a full disk or a closed pipe.
    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "closed",
            ))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A writer that takes every byte and fails only when it is flushed.
    struct FailsOnFlush(Vec<u8>);

    impl Write for FailsOnFlush {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("no room"))
        }
    }

    #[test]
    fn a_write_that_fails_is_kept_and_the_later_ones_fail_too() {
        let mut sink = Broken;
        let mut out = CheckedOut {
            inner: &mut sink,
            error: None,
        };
        assert!(writeln!(out, "first").is_err());
        assert!(writeln!(out, "second").is_err());
        let error = out.finish().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn the_flush_at_the_end_is_checked() {
        let mut sink = FailsOnFlush(Vec::new());
        let mut out = CheckedOut {
            inner: &mut sink,
            error: None,
        };
        writeln!(out, "all of it").unwrap();
        assert!(out.finish().is_err());
        let mut fine = Vec::new();
        let mut out = CheckedOut {
            inner: &mut fine,
            error: None,
        };
        writeln!(out, "all of it").unwrap();
        out.finish().unwrap();
        assert_eq!(fine, b"all of it\n");
    }

    #[test]
    fn a_result_that_cannot_be_written_ends_with_the_exit_code_2() {
        // whatever the command prints, nothing of it can be written: the exit is never 0 or 1 with a result cut short
        let mut err = Vec::new();
        let code = run(
            &["--help".to_string()],
            &mut FailsOnFlush(Vec::new()),
            &mut err,
        );
        assert_eq!(code, 2);
    }

    #[test]
    fn only_a_regular_file_is_read_and_never_more_than_the_limit() {
        let dir = std::env::temp_dir().join(format!("cli-read-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // a folder is not a regular file
        assert!(read_text(&dir, 1024).is_err());
        let file = dir.join("input.json");
        std::fs::write(&file, "x".repeat(100)).unwrap();
        assert!(read_text(&file, 99).is_err());
        assert_eq!(read_text(&file, 100).unwrap().len(), 100);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
