// =============================================================================
// EH3D-DESIGN-HISTORY - tests/flow.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The first step of the example of `docs/SUITE_FLOW.md`: the history of the two revisions of the box, which the verifier, the explorer and the passport read.
//! `board.eh3d` is a test project of the format specification of the suite (`vectors/valid/two-branches.eh3d`), with a board of PHOENIX-PCB.

use eh3d_design_history::cli::run;
use eh3d_design_history::config::Config;
use eh3d_design_history::revision::read;
use std::path::PathBuf;

fn data(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join(name)
        .to_str()
        .unwrap()
        .to_string()
}

fn call(list: &[&str]) {
    let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));
}

#[test]
fn the_history_of_the_example_is_made_from_its_two_revisions() {
    let work = tempfile::tempdir().unwrap();
    let at = |name: &str| work.path().join(name).to_str().unwrap().to_string();
    let (r1, r2) = (data("box-r1.eh3d"), data("box-r2.eh3d"));
    let (first, second) = (at("history-r1.json"), at("history.json"));
    call(&["record", "-", &r1, "--name", "r1", "--out", &first]);
    call(&[
        "record",
        &r1,
        &r2,
        "--history",
        &first,
        "--name",
        "r2",
        "--out",
        &second,
    ]);
    for (made, name) in [
        (first, "flow/history-r1.json"),
        (second, "flow/history.json"),
    ] {
        assert_eq!(
            std::fs::read_to_string(made).unwrap(),
            std::fs::read_to_string(data(name)).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn a_board_of_a_project_is_read_object_by_object() {
    let revision = read(&data("board.eh3d"), &Config::default()).unwrap();
    assert_eq!(revision.objects["pcb/board.name"].value, "\"synthetic\"");
    assert!(revision.objects.contains_key("pcb/board.outline"));
    assert!(!revision.objects.contains_key("pcb/file:board.json"));
    // a map keyed by identifiers that is empty has no object
    assert!(!revision.objects.contains_key("pcb/board.components"));
}
