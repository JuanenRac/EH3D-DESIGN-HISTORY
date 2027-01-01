// =============================================================================
// EH3D-DESIGN-HISTORY - tests/revisions.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The operations of real revisions. The files of `tests/data` were written by the command line of PHOENIX-CAD 0.2.2 from its own example box:
//! `box-r1.eh3d` is the box saved in a project of the suite, and `box-r2.eh3d` is the same file after the program set the variable `width` to 70 mm,
//! added the variable `depth` and chose millimetres with two decimals, and saved again. `box-r1.phoenixproj` is the example itself.

use eh3d_design_history::cli::{run, run_in};
use eh3d_design_history::config::Config;
use eh3d_design_history::history::{History, How};
use eh3d_design_history::revision::{changes, read, records_that_differ};
use eh3d_design_history::texts::Lang;
use std::path::PathBuf;

fn data(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

fn call_in(lang: Lang, list: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_in(lang, &args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn call(list: &[&str]) -> (i32, String, String) {
    call_in(Lang::En, list)
}

#[test]
fn a_history_from_the_design_tool_is_read_and_checked() {
    let config = Config::default();
    let first = read(&data("box-r1.eh3d"), &config).unwrap();
    let second = read(&data("box-r2.eh3d"), &config).unwrap();
    let mut history = History::default();
    history
        .record(
            &changes(&Default::default(), &first, &config),
            Some("first"),
            &config,
        )
        .unwrap();
    history
        .record(&changes(&first, &second, &config), Some("wider"), &config)
        .unwrap();
    assert!(history.check(&config).is_empty());
    let from = history.position("first").unwrap();
    let made: Vec<(&str, &str)> = history.entries[from..]
        .iter()
        .map(|e| (e.kind.as_str(), e.object.as_str()))
        .collect();
    assert_eq!(
        made,
        [
            ("object-created", "cad/domain:units"),
            ("object-created", "cad/variable:depth"),
            ("object-changed", "cad/variable:width"),
            ("program-save", "branch:cad"),
        ]
    );
    let width = history
        .entries
        .iter()
        .rfind(|e| e.object == "cad/variable:width")
        .unwrap();
    assert_eq!(width.before.as_deref(), Some("variable width 60000000"));
    assert_eq!(width.after.as_deref(), Some("variable width 70000000"));
    assert_eq!(
        history.entries.last().unwrap().summary,
        "cad 0.2.2 save 2030-01-02T10:00:00Z"
    );
    // the same revisions give the same history, byte for byte
    let mut again = History::default();
    again
        .record(
            &changes(&Default::default(), &first, &config),
            Some("first"),
            &config,
        )
        .unwrap();
    again
        .record(&changes(&first, &second, &config), Some("wider"), &config)
        .unwrap();
    assert_eq!(again.to_json().unwrap(), history.to_json().unwrap());
}

#[test]
fn the_project_file_of_the_design_tool_and_its_branch_give_the_same_objects() {
    let config = Config::default();
    let file = read(&data("box-r1.phoenixproj"), &config).unwrap();
    let suite = read(&data("box-r1.eh3d"), &config).unwrap();
    for (id, object) in &file.objects {
        assert_eq!(suite.objects.get(id), Some(object), "{id}");
    }
    assert!(suite.objects.contains_key("branch:cad"));
    assert!(file.objects.contains_key("cad/parameter:inner_width"));
    assert!(file
        .objects
        .contains_key("cad/board-hole:018bcfe5-6800-7001-8000-000000000001"));
}

#[test]
fn two_named_states_are_compared_by_their_net_effect_in_both_directions() {
    let config = Config::default();
    let first = read(&data("box-r1.eh3d"), &config).unwrap();
    let second = read(&data("box-r2.eh3d"), &config).unwrap();
    let mut history = History::default();
    let nothing = Default::default();
    for (a, b, name) in [
        (&nothing, &first, "one"),
        (&first, &second, "two"),
        (&second, &first, "back"),
    ] {
        history
            .record(&changes(a, b, &config), Some(name), &config)
            .unwrap();
    }
    let at = |name: &str| history.position(name).unwrap();
    assert!(history.between(at("one"), at("back"), &config).is_empty());
    let forward = history.between(at("one"), at("two"), &config);
    let how: Vec<(How, &str)> = forward.iter().map(|d| (d.how, d.object.as_str())).collect();
    assert_eq!(
        how,
        [
            (How::Added, "cad/domain:units"),
            (How::Added, "cad/variable:depth"),
            (How::Changed, "cad/variable:width"),
        ]
    );
    let back = history.between(at("two"), at("one"), &config);
    assert_eq!(back[0].how, How::Removed);
    assert_eq!(back[2].before, forward[2].after);
    assert_eq!(history.position("0"), Some(0));
    assert_eq!(history.position("999999"), None);
    assert_eq!(history.position("nothing"), None);
}

#[test]
fn diff_record_and_between_work_from_the_command_line() {
    let work = tempfile::tempdir().unwrap();
    let (r1, r2) = (data("box-r1.eh3d"), data("box-r2.eh3d"));
    let (code, text, _) = call(&["diff", &r1, &r2]);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.contains(
            "changed: cad/variable:width: variable width 60000000 -> variable width 70000000"
        ),
        "{text}"
    );
    assert!(text.ends_with("# 4 differences\n"), "{text}");
    assert_eq!(call(&["diff", &r1, &r1]).0, 0);
    let one = work.path().join("one.json");
    let two = work.path().join("two.json");
    let (one, two) = (one.to_str().unwrap(), two.to_str().unwrap());
    let (code, text, err) = call(&["record", "-", &r1, "--name", "one", "--out", one]);
    assert_eq!(code, 0, "{err}");
    assert!(text.starts_with("recorded "), "{text}");
    let (code, _, err) = call(&[
        "record",
        &r1,
        &r2,
        "--history",
        one,
        "--name",
        "two",
        "--out",
        two,
    ]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(call(&["check", two]).0, 0);
    let (code, text, _) = call(&["between", two, "one", "two"]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("added: cad/variable:depth"), "{text}");
    assert_eq!(call(&["between", two, "two", "two"]).0, 0);
    // a history that is written is never replaced, a name is never used twice, and a point must exist
    let (code, _, err) = call(&["record", &r1, &r2, "--out", two]);
    assert_eq!(code, 2, "{err}");
    let (code, _, err) = call(&["record", &r1, &r2, "--history", two, "--name", "two"]);
    assert_eq!(code, 2, "{err}");
    assert_eq!(call(&["between", two, "one", "three"]).0, 2);
    // without --out the history is printed and can be read back
    let (code, text, _) = call(&["record", &r1, &r2, "--history", one]);
    assert_eq!(code, 0);
    assert!(History::from_json(&text, &Config::default()).is_ok());
}

#[test]
fn a_project_that_cannot_be_read_is_told_in_one_line_with_its_reason() {
    let work = tempfile::tempdir().unwrap();
    let good = std::fs::read(data("box-r1.eh3d")).unwrap();
    let broken = work.path().join("broken.eh3d");
    std::fs::write(&broken, &good[..good.len() / 2]).unwrap();
    let text = work.path().join("text.phoenixproj");
    std::fs::write(&text, "hello\n").unwrap();
    for path in [&broken, &text, &work.path().join("missing.eh3d")] {
        let path = path.to_str().unwrap();
        let (code, out, err) = call(&["diff", "-", path]);
        assert_eq!(code, 2, "{out}");
        assert!(err.starts_with("error: "), "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
    }
    let (_, _, err) = call(&["diff", "-", broken.to_str().unwrap()]);
    assert!(err.contains("EH3D-PKG-"), "{err}");
}

#[test]
fn the_command_line_speaks_the_eight_languages() {
    let (r1, r2) = (data("box-r1.eh3d"), data("box-r2.eh3d"));
    let mut summaries = std::collections::BTreeSet::new();
    for lang in Lang::ALL {
        let (code, text, _) = call(&["--lang", lang.code(), "diff", &r1, &r2]);
        assert_eq!(code, 1);
        summaries.insert(text.lines().last().unwrap().to_string());
        let (code, _, usage) = call_in(lang, &["nothing"]);
        assert_eq!(code, 2);
        assert!(usage.contains("eh3d-design-history"), "{usage}");
    }
    assert_eq!(summaries.len(), 8, "{summaries:?}");
    let (_, spanish, _) = call(&["--lang", "es", "diff", &r1, &r2]);
    assert!(
        spanish.contains("cambiado: cad/variable:width"),
        "{spanish}"
    );
    let (code, _, err) = call(&["--lang", "xx", "diff", &r1, &r2]);
    assert_eq!(code, 2, "{err}");
    let mut out = Vec::new();
    let mut err = Vec::new();
    assert_eq!(run(&[], &mut out, &mut err), 2);
}

fn text_of(name: &str) -> String {
    std::fs::read_to_string(data(name)).unwrap()
}

/// A copy of a project of the design tool whose mechanical domain was rewritten, with its length made right again.
fn rewritten(
    work: &std::path::Path,
    name: &str,
    from: &str,
    edit: impl Fn(&str) -> String,
) -> String {
    let text = text_of(from);
    let (first, rest) = text.split_once('\n').unwrap();
    let (header, rest) = rest.split_once('\n').unwrap();
    let words: Vec<&str> = header.split(' ').collect();
    assert_eq!(words[..2], ["domain", "mechanical"], "{header}");
    let length: usize = words[3].parse().unwrap();
    let data = edit(&rest[..length]);
    let out = format!(
        "{first}\ndomain mechanical {} {}\n{data}{}",
        words[2],
        data.len(),
        &rest[length..]
    );
    let path = work.join(name);
    std::fs::write(&path, out).unwrap();
    path.to_string_lossy().into_owned()
}

/// The kind and the object of each change between two project files, without the notes of the programs.
fn made(before: &str, after: &str) -> Vec<(String, String)> {
    let config = Config::default();
    changes(
        &read(before, &config).unwrap(),
        &read(after, &config).unwrap(),
        &config,
    )
    .into_iter()
    .map(|c| (c.kind, c.object))
    .collect()
}

const USB_STEP: &str = "cad/step:018bcfe5-6800-700a-8000-00000000000a";

#[test]
fn a_design_with_an_extrusion_is_compared_object_by_object() {
    let work = tempfile::tempdir().unwrap();
    let extruded = data("box-v2.phoenixproj");
    let moved = rewritten(
        work.path(),
        "moved.phoenixproj",
        "box-v2.phoenixproj",
        |m| m.replace("usb front 30000000", "usb front 31000000"),
    );
    assert_eq!(
        made(&extruded, &moved),
        [("object-changed".to_string(), USB_STEP.to_string())]
    );
    // the first extrusion removes nothing: the steps that were there are the same objects
    let added = made(&data("box-v1.phoenixproj"), &extruded);
    assert!(
        added.iter().all(|(kind, _)| kind != "object-deleted"),
        "{added:?}"
    );
    assert!(
        added
            .iter()
            .any(|(kind, object)| kind == "object-created" && object.starts_with("cad/step:")),
        "{added:?}"
    );
    assert!(
        added.iter().all(|(_, object)| object != USB_STEP),
        "{added:?}"
    );
    let (code, _, err) = call(&["diff", &extruded, &moved]);
    assert_eq!((code, err.as_str()), (1, ""));
}

#[test]
fn every_format_version_of_the_design_tool_is_read() {
    let work = tempfile::tempdir().unwrap();
    let config = Config::default();
    let mut files: Vec<String> = ["box-v1", "box-v2", "box-v7", "box-v8"]
        .iter()
        .map(|name| data(&format!("{name}.phoenixproj")))
        .collect();
    for version in 3..=6 {
        files.push(rewritten(
            work.path(),
            &format!("v{version}.phoenixproj"),
            "box-v2.phoenixproj",
            |m| m.replacen("mechanical 2", &format!("mechanical {version}"), 1),
        ));
    }
    for file in files {
        let objects = read(&file, &config).unwrap().objects;
        assert!(objects.contains_key(USB_STEP), "{file}");
        assert!(!objects.contains_key("cad/domain:mechanical"), "{file}");
        let (code, _, err) = call(&["diff", &file, &file]);
        assert_eq!((code, err.as_str()), (0, ""), "{file}");
    }
}

#[test]
fn a_design_that_cannot_be_read_by_objects_is_one_block_and_is_told() {
    let work = tempfile::tempdir().unwrap();
    let known = data("box-v1.phoenixproj");
    let newer = rewritten(
        work.path(),
        "newer.phoenixproj",
        "box-v1.phoenixproj",
        |m| m.replacen("mechanical 1", "mechanical 9", 1),
    );
    let odd = rewritten(work.path(), "odd.phoenixproj", "box-v1.phoenixproj", |m| {
        m.replacen("[board]\n", "[solids]\nsolid 1\n[board]\n", 1)
    });
    let block = [(
        "object-changed".to_string(),
        "cad/domain:mechanical".to_string(),
    )];
    for unread in [&newer, &odd] {
        // nothing is told as removed or added: the two designs are compared as one block
        assert_eq!(made(&known, unread), block);
        assert_eq!(made(unread, &known), block);
        for list in [["diff", &known, unread], ["diff", unread, &known]] {
            let (code, out, err) = call(&list);
            assert_eq!(code, 1, "{out}");
            assert!(out.ends_with("# 1 differences\n"), "{out}");
            assert_eq!(err.lines().count(), 1, "{err}");
            assert!(err.contains("PHOENIX-DHIS-006"), "{err}");
        }
        // equal files still say that they were not compared object by object
        let (code, _, err) = call(&["diff", unread, unread]);
        assert_eq!(code, 0);
        assert!(err.contains("PHOENIX-DHIS-006"), "{err}");
        // what record prints is still a history, and the operation says how it was compared
        let (code, out, err) = call(&["record", &known, unread]);
        assert_eq!(code, 0, "{err}");
        assert!(err.contains("PHOENIX-DHIS-006"), "{err}");
        let history = History::from_json(&out, &Config::default()).unwrap();
        assert!(
            history.entries[0]
                .summary
                .ends_with("not compared object by object"),
            "{}",
            history.entries[0].summary
        );
    }
    let (_, _, err) = call(&["diff", "-", &newer]);
    assert!(err.contains("version 9"), "{err}");
    let mut messages = std::collections::BTreeSet::new();
    for lang in Lang::ALL {
        let (_, _, err) = call(&["--lang", lang.code(), "diff", "-", &newer]);
        assert!(err.contains("PHOENIX-DHIS-006"), "{err}");
        messages.insert(err);
    }
    assert_eq!(messages.len(), 8, "{messages:?}");
}

#[test]
fn two_steps_in_another_order_are_a_difference() {
    let work = tempfile::tempdir().unwrap();
    let swapped = rewritten(
        work.path(),
        "swapped.phoenixproj",
        "box-v2.phoenixproj",
        |m| {
            let mut lines: Vec<&str> = m.split('\n').collect();
            let at: Vec<usize> = lines
                .iter()
                .enumerate()
                .filter(|(_, l)| l.starts_with("step "))
                .map(|(i, _)| i)
                .collect();
            lines.swap(at[0], at[1]);
            lines.join("\n")
        },
    );
    assert_eq!(
        made(&data("box-v2.phoenixproj"), &swapped),
        [("object-changed".to_string(), "cad/step-order".to_string())]
    );
}

#[test]
fn a_known_last_hash_shows_a_history_whose_end_was_cut_off() {
    let work = tempfile::tempdir().unwrap();
    let mut history = History::default();
    history
        .append("create", "r1", "a rule", None, None)
        .unwrap();
    let cut = history.to_json().unwrap();
    history.append("change", "r1", "wider", None, None).unwrap();
    let last = history.entries[1].hash.clone();
    let (whole, short) = (work.path().join("a.json"), work.path().join("b.json"));
    std::fs::write(&whole, history.to_json().unwrap()).unwrap();
    std::fs::write(&short, cut).unwrap();
    let (whole, short) = (whole.to_str().unwrap(), short.to_str().unwrap());
    assert_eq!(call(&["check", whole, "--expect-last", &last]).0, 0);
    assert_eq!(call(&["check", short]).0, 0);
    let (code, text, _) = call(&["check", short, "--expect-last", &last]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains(&last), "{text}");
    assert_eq!(call(&["log", short, "--expect-last", &last]).0, 2);
}

#[test]
fn a_state_name_of_digits_is_refused() {
    let work = tempfile::tempdir().unwrap();
    let out = work.path().join("h.json");
    let (code, _, err) = call(&[
        "record",
        "-",
        &data("box-r1.eh3d"),
        "--name",
        "5",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 2, "{err}");
    assert!(!out.exists());
}

#[test]
fn the_limit_of_the_log_of_a_project_is_a_setting() {
    let work = tempfile::tempdir().unwrap();
    let cfg = work.path().join("c.cfg");
    std::fs::write(&cfg, "max_audit_bytes = 1\n").unwrap();
    let r2 = data("box-r2.eh3d");
    assert_eq!(call(&["diff", &r2, &r2]).0, 0);
    let (code, _, err) = call(&["--config", cfg.to_str().unwrap(), "diff", &r2, &r2]);
    assert_eq!(code, 2, "{err}");
}

#[test]
fn a_record_of_a_branch_that_differs_is_told_apart_from_its_files() {
    let config = Config::default();
    let first = read(&data("board.eh3d"), &config).unwrap();
    let record = &first.records["cad"];
    assert!(record.contains("depends"), "{record}");
    assert!(!record.contains("content_hash"), "{record}");
    let mut signed = first.clone();
    signed
        .records
        .insert("cad".into(), format!("{record} signed"));
    assert_eq!(records_that_differ(&first, &signed), ["cad"]);
    assert!(records_that_differ(&first, &first).is_empty());
    let (r1, r2) = (data("box-r1.eh3d"), data("box-r2.eh3d"));
    assert_eq!(call(&["diff", &r1, &r2]).2, "");
}
