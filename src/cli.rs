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
use crate::history::{History, How};
use crate::revision::{self, Change, Revision, Unread, CHANGED_KIND};
use crate::texts::{self, fill, Lang, Text};
use crate::Code;
use eh3d_cli_kit::args::{refuse_unknown, take_value, Usage};
use eh3d_cli_kit::out::CheckedOut;
use eh3d_cli_kit::text::one_line;
use std::io::Write;
use std::path::Path;

/// Reads an input file by the rule of the suite (`eh3d-cli-kit`): only a regular file, never more than the limit, UTF-8.
fn read_text(path: &Path, limit: u64) -> Result<String, HistoryError> {
    eh3d_cli_kit::text::read_text(path, limit).map_err(|error| {
        let io = |kind, message: &str| HistoryError::Io {
            path: path.to_path_buf(),
            source: std::io::Error::new(kind, message.to_string()),
        };
        match error.code {
            eh3d_safepath::SafeCode::TooLarge => HistoryError::TooLarge { what: "input file" },
            eh3d_safepath::SafeCode::NotRegularFile => {
                io(std::io::ErrorKind::InvalidInput, "it is not a regular file")
            }
            eh3d_safepath::SafeCode::NotUtf8 => io(
                std::io::ErrorKind::InvalidData,
                "stream did not contain valid UTF-8",
            ),
            _ => HistoryError::Io {
                path: path.to_path_buf(),
                source: std::io::Error::other(error.detail),
            },
        }
    })
}

/// Run the command line with the given arguments (without the program name), in English unless `--lang` says another language. Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    run_in(Lang::En, args, out, err)
}

/// [`run`] in the language `lang` unless `--lang` says another one.
pub fn run_in(lang: Lang, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut args = args.to_vec();
    let lang = match take_value(&mut args, "--lang") {
        Ok(None) => lang,
        Ok(Some(code)) => match Lang::from_code(&code) {
            Some(lang) => lang,
            None => return usage(lang, err),
        },
        Err(wrong) => {
            say_error(lang, &wrong.message(lang), err);
            return 2;
        }
    };
    let mut checked = CheckedOut::new(out);
    let code = run_unchecked(lang, args, &mut checked, err);
    match checked.finish() {
        Ok(()) => code,
        Err(error) => {
            let message = fill(lang.pick(&texts::NOT_WRITTEN), &[&error.to_string()]);
            say_error(lang, &message, err);
            2
        }
    }
}

fn say_error(lang: Lang, message: &str, err: &mut dyn Write) {
    let line = fill(lang.pick(&texts::ERROR), &[message]);
    let _ = writeln!(err, "{}", one_line(&line));
}

fn usage(lang: Lang, err: &mut dyn Write) -> i32 {
    let _ = err.write_all(lang.pick(&texts::USAGE).as_bytes());
    2
}

/// The command line itself; what it prints goes through [`CheckedOut`].
fn run_unchecked(lang: Lang, args: Vec<String>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        let _ = out.write_all(lang.pick(&texts::USAGE).as_bytes());
        return 0;
    }
    match dispatch(lang, args, out, err) {
        Ok(code) => code,
        Err(Stop::Usage) => usage(lang, err),
        Err(Stop::Wrong(wrong)) => {
            say_error(lang, &wrong.message(lang), err);
            2
        }
        Err(Stop::Failed(error)) => {
            say_error(lang, &error.message(lang), err);
            2
        }
    }
}

/// Why a command stops without a result.
enum Stop {
    Usage,
    Wrong(Usage),
    Failed(HistoryError),
}

impl From<HistoryError> for Stop {
    fn from(error: HistoryError) -> Stop {
        Stop::Failed(error)
    }
}

impl From<Usage> for Stop {
    fn from(wrong: Usage) -> Stop {
        Stop::Wrong(wrong)
    }
}

/// Writes a new file; a file that exists is never replaced.
fn write_new(path: &str, text: &str) -> Result<(), HistoryError> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()
        })
        .map_err(|source| HistoryError::Io {
            path: Path::new(path).to_path_buf(),
            source,
        })
}

fn line(out: &mut dyn Write, lang: Lang, text: &Text, values: &[&str]) {
    let _ = writeln!(out, "{}", one_line(&fill(lang.pick(text), values)));
}

/// The lines of the changes between two revisions.
fn print_changes(out: &mut dyn Write, lang: Lang, list: &[Change], config: &Config) {
    for c in list {
        let (before, after) = (
            c.before.as_deref().unwrap_or(""),
            c.after.as_deref().unwrap_or(""),
        );
        if c.kind == config.create_kind {
            line(out, lang, &texts::D_ADDED, &[&c.object]);
        } else if c.kind == config.delete_kind {
            line(out, lang, &texts::D_REMOVED, &[&c.object]);
        } else if c.kind == CHANGED_KIND {
            line(out, lang, &texts::D_CHANGED, &[&c.object, before, after]);
        } else {
            line(out, lang, &texts::D_PROGRAM, &[&c.summary]);
        }
    }
    line(out, lang, &texts::D_SUMMARY, &[&list.len().to_string()]);
}

/// One warning for each mechanical design of a revision that was not read object by object. They go to the error output, so that a history
/// printed by `record` stays as it is.
fn warn_unread(err: &mut dyn Write, lang: Lang, path: &str, revision: &Revision) {
    let code = Code::NotByObject.as_str();
    for (branch, design) in &revision.mechanical {
        let text = match design.unread {
            None => continue,
            Some(Unread::Version(version)) => fill(
                lang.pick(&texts::W_DESIGN_VERSION),
                &[code, path, branch, &version.to_string()],
            ),
            Some(Unread::Text) => fill(lang.pick(&texts::W_DESIGN_TEXT), &[code, path, branch]),
        };
        let _ = writeln!(err, "{}", one_line(&text));
    }
}

/// One warning for each branch whose record differs: it is not compared field by field and no operation tells it.
fn warn_records(err: &mut dyn Write, lang: Lang, before: &Revision, after: &Revision) {
    for branch in revision::records_that_differ(before, after) {
        let text = fill(lang.pick(&texts::W_RECORD), &[branch]);
        let _ = writeln!(err, "{}", one_line(&text));
    }
}

fn dispatch(
    lang: Lang,
    mut args: Vec<String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, Stop> {
    let mut config = Config::default();
    if let Some(path) = take_value(&mut args, "--config")? {
        config = Config::parse(&read_text(Path::new(&path), 1024 * 1024)?)?;
    }
    let history_file = take_value(&mut args, "--history")?;
    let name = take_value(&mut args, "--name")?;
    let output = take_value(&mut args, "--out")?;
    let expected = take_value(&mut args, "--expect-last")?;
    refuse_unknown(&args)?;
    if expected.is_some() && args.first().map(String::as_str) != Some("check") {
        return Err(Stop::Usage);
    }
    let records = args.first().map(String::as_str) == Some("record");
    if !records && (history_file.is_some() || name.is_some() || output.is_some()) {
        return Err(Stop::Usage);
    }
    let load = |path: &str| -> Result<History, HistoryError> {
        let text = read_text(Path::new(path), config.max_file_bytes)?;
        History::from_json(&text, &config)
    };
    let rest: Vec<&str> = args.iter().map(String::as_str).collect();
    match rest.as_slice() {
        ["check", file] => {
            let history = load(file)?;
            let mut findings = history.check(&config);
            findings.extend(expected.as_deref().and_then(|h| history.check_last(h)));
            for f in &findings {
                let place = match f.index {
                    Some(i) if f.seq != i as u64 + 1 => {
                        fill(lang.pick(&texts::POSITION), &[&(i + 1).to_string()])
                    }
                    _ => String::new(),
                };
                let _ = writeln!(
                    out,
                    "{} #{}{}: {}",
                    f.code.as_str(),
                    f.seq,
                    place,
                    one_line(&f.message_in(lang))
                );
            }
            line(
                out,
                lang,
                &texts::SUMMARY_CHECK,
                &[
                    &history.entries.len().to_string(),
                    &findings.len().to_string(),
                ],
            );
            Ok(if findings.is_empty() { 0 } else { 1 })
        }
        ["log", file] => {
            let history = load(file)?;
            for e in &history.entries {
                let text = format!("{} {} {} {}", e.seq, e.kind, e.object, e.summary);
                let _ = writeln!(out, "{}", one_line(&text));
            }
            Ok(0)
        }
        ["compare", first, second] => {
            let (a, b) = (load(first)?, load(second)?);
            let d = a.compare(&b);
            line(out, lang, &texts::COMMON_OPS, &[&d.common.to_string()]);
            for (text, entries) in [
                (&texts::ONLY_FIRST, &d.only_a),
                (&texts::ONLY_SECOND, &d.only_b),
            ] {
                for e in entries {
                    let what = format!("{} {} {}", e.seq, e.kind, e.object);
                    line(out, lang, text, &[&what]);
                }
            }
            for name in &d.states_differ {
                line(out, lang, &texts::STATE_DIFFERS, &[name]);
            }
            Ok(
                if d.only_a.is_empty() && d.only_b.is_empty() && d.states_differ.is_empty() {
                    0
                } else {
                    1
                },
            )
        }
        ["diff", before, after] => {
            let (a, b) = (
                revision::read(before, &config)?,
                revision::read(after, &config)?,
            );
            warn_unread(err, lang, before, &a);
            warn_unread(err, lang, after, &b);
            warn_records(err, lang, &a, &b);
            let list = revision::changes(&a, &b, &config);
            print_changes(out, lang, &list, &config);
            Ok(if list.is_empty() { 0 } else { 1 })
        }
        ["record", before, after] => {
            let mut history = match &history_file {
                Some(file) => load(file)?,
                None => History::default(),
            };
            let (a, b) = (
                revision::read(before, &config)?,
                revision::read(after, &config)?,
            );
            warn_unread(err, lang, before, &a);
            warn_unread(err, lang, after, &b);
            warn_records(err, lang, &a, &b);
            let list = revision::changes(&a, &b, &config);
            history.record(&list, name.as_deref(), &config)?;
            let text = history.to_json()?;
            // what is written has to be readable with the same settings
            History::from_json(&text, &config)?;
            match &output {
                Some(file) => {
                    write_new(file, &format!("{text}\n"))?;
                    line(
                        out,
                        lang,
                        &texts::RECORDED,
                        &[&list.len().to_string(), &history.entries.len().to_string()],
                    );
                }
                None => {
                    let _ = writeln!(out, "{text}");
                }
            }
            Ok(0)
        }
        ["between", file, from, to] => {
            let history = load(file)?;
            let point = |p: &str| {
                history
                    .position(p)
                    .ok_or_else(|| HistoryError::Point(p.to_string()))
            };
            let list = history.between(point(from)?, point(to)?, &config);
            for d in &list {
                match d.how {
                    How::Added => line(out, lang, &texts::D_ADDED, &[&d.object]),
                    How::Removed => line(out, lang, &texts::D_REMOVED, &[&d.object]),
                    How::Changed => line(
                        out,
                        lang,
                        &texts::D_CHANGED,
                        &[
                            &d.object,
                            d.before.as_deref().unwrap_or(""),
                            d.after.as_deref().unwrap_or(""),
                        ],
                    ),
                }
            }
            line(out, lang, &texts::D_SUMMARY, &[&list.len().to_string()]);
            Ok(if list.is_empty() { 0 } else { 1 })
        }
        _ => Err(Stop::Usage),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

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
        let mut out = CheckedOut::new(&mut sink);
        assert!(writeln!(out, "first").is_err());
        assert!(writeln!(out, "second").is_err());
        let error = out.finish().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn the_flush_at_the_end_is_checked() {
        let mut sink = FailsOnFlush(Vec::new());
        let mut out = CheckedOut::new(&mut sink);
        writeln!(out, "all of it").unwrap();
        assert!(out.finish().is_err());
        let mut fine = Vec::new();
        let mut out = CheckedOut::new(&mut fine);
        writeln!(out, "all of it").unwrap();
        out.finish().unwrap();
        assert_eq!(fine, b"all of it\n");
    }

    #[test]
    fn a_result_that_cannot_be_written_ends_with_the_exit_code_2() {
        // --help and -h are not a wrong use: the usage goes to the normal output
        for flag in ["--help", "-h"] {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            assert_eq!(run(&[flag.to_string()], &mut out, &mut err), 0, "{flag}");
            assert!(!out.is_empty() && err.is_empty(), "{flag}");
        }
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
