// =============================================================================
// EH3D-DESIGN-HISTORY - src/revision.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! A revision of a project as the programs of the suite wrote it, and the operations that take one revision to another.
//!
//! A revision is read from a project file of the suite (`.eh3d`, every entry checked against its integrity record) or from a project file of
//! PHOENIX-CAD (`.phoenixproj`). It is a list of **objects** with stable identities and the text of each one:
//!
//! * `branch:<id>`: a branch of the project, with the program and the format of the branch;
//! * `<branch>/file:<name>`: a file of a branch, with its SHA-256;
//! * `<branch>/encrypted`: an encrypted branch, with its content hash (its files are never opened);
//! * of the board project (`pcb/board.json` and `pcb/schematic.json`): `pcb/board.<member>:<id>` for each entry of a map keyed by identifiers
//!   (components, nets, tracks, vias...), so a part that is moved is a change of that part, and `pcb/board.<member>` for every other member;
//! * of the CAD project: `cad/base:<name>`, `cad/variable:<name>`, `cad/parameter:<name>`, `cad/step:<id>` (the identity PHOENIX-CAD gives the step,
//!   so renaming it is a change, not a removal and an addition), `cad/tip`, `cad/board`, `cad/board-hole:<id>` and `cad/domain:<name>`.
//!
//! The mechanical design of PHOENIX-CAD is read object by object in the versions [`MECHANICAL_VERSIONS`] of its text. A newer version, or a text
//! that is not understood, is one object (`cad/domain:mechanical`) and [`Revision::mechanical`] says why: nothing of it is passed over in silence.
//!
//! The two revisions also give the saves and signatures that the programs wrote in the audit log of the project: those that the newer
//! revision has and the older one does not.

use crate::config::Config;
use crate::error::HistoryError;
use eh3d_container::Container;
use eh3d_project::{OpenOptions, Project};
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

/// The name of the project file of PHOENIX-CAD inside its branch.
const CAD_PROJECT: &str = "project.phoenixproj";
/// The longest text of an unknown domain kept as it is; a longer one, or one that is not text, is kept as its SHA-256.
const MAX_PLAIN: usize = 200;
/// The versions of the text of the mechanical design that are read object by object.
pub const MECHANICAL_VERSIONS: std::ops::RangeInclusive<u32> = 1..=8;
/// What the name of a mechanical design that is one object ends with; it is stored in the history.
const AS_ONE_BLOCK: &str = "not compared object by object";

/// The kind of an operation that changes an object.
pub const CHANGED_KIND: &str = "object-changed";

/// One object of a revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    /// A name for a person.
    pub label: String,
    /// The text of the object: two revisions hold the same object when it is equal.
    pub value: String,
}

/// A revision of a project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Revision {
    /// The objects by their stable identity.
    pub objects: BTreeMap<String, Object>,
    /// The lines of the audit log of the project, oldest first.
    pub log: Vec<String>,
    /// The mechanical design of each branch that has one.
    pub mechanical: BTreeMap<String, Mechanical>,
    /// The record of each branch without its content hash (program version, dependencies, seal and signature).
    pub records: BTreeMap<String, String>,
}

/// What is known of the mechanical design of a branch besides its objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mechanical {
    /// The whole design as the value of one object.
    pub block: String,
    /// Why it was not read object by object; `None` when it was.
    pub unread: Option<Unread>,
    /// The identities of the steps in the order of the file; empty when it was not read object by object.
    pub steps: Vec<String>,
}

/// Why a mechanical design was not read object by object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// Its text is of a version outside [`MECHANICAL_VERSIONS`].
    Version(u32),
    /// Its text is not understood.
    Text,
}

/// One operation that takes a revision to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The kind of the operation.
    pub kind: String,
    /// The identity of the object.
    pub object: String,
    /// A sentence for a person, in English: it is stored in the history and takes part in its hash.
    pub summary: String,
    /// The text before.
    pub before: Option<String>,
    /// The text after.
    pub after: Option<String>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn put(out: &mut BTreeMap<String, Object>, id: String, label: String, value: String) {
    // two lines of one identity (the points of an outline) are one object
    match out.get_mut(&id) {
        Some(object) => {
            object.value.push('\n');
            object.value.push_str(&value);
        }
        None => {
            out.insert(id, Object { label, value });
        }
    }
}

/// `%20` is a space again, `~` is no name (the way PHOENIX-CAD writes a name in one word).
fn unescape(word: &str) -> String {
    if word == "~" {
        return String::new();
    }
    let bytes = word.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let code = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], code) {
            (b'%', Some(v)) => {
                out.push(v);
                i += 3;
            }
            (b, _) => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn looks_like_id(word: &str) -> bool {
    word.len() == 36 && word.bytes().filter(|b| *b == b'-').count() == 4
}

/// The version in the first line of the mechanical design (`mechanical <version>`).
fn mechanical_version(data: &[u8]) -> Option<u32> {
    let first = data.split(|b| *b == b'\n').next()?;
    let word = std::str::from_utf8(first)
        .ok()?
        .strip_prefix("mechanical ")?;
    word.parse().ok().filter(|v: &u32| v.to_string() == word)
}

/// The objects of the domain `mechanical`. Nothing is added to `out` when the whole text cannot be read object by object.
fn mechanical(
    branch: &str,
    data: &[u8],
    out: &mut BTreeMap<String, Object>,
) -> Result<Vec<String>, Unread> {
    let version = mechanical_version(data).ok_or(Unread::Text)?;
    if !MECHANICAL_VERSIONS.contains(&version) {
        return Err(Unread::Version(version));
    }
    let text = std::str::from_utf8(data).map_err(|_| Unread::Text)?;
    let mut found = BTreeMap::new();
    let mut steps = Vec::new();
    let mut section = "";
    for line in text.lines().skip(1) {
        if line.starts_with('[') && line.ends_with(']') {
            if !["[parameters]", "[steps]", "[board]"].contains(&line) {
                return Err(Unread::Text);
            }
            section = line;
            continue;
        }
        let words: Vec<&str> = line.split(' ').collect();
        match (section, words.as_slice()) {
            ("[parameters]", [what @ ("base" | "variable" | "param"), name, ..]) => {
                let what = if *what == "param" { "parameter" } else { what };
                put(
                    &mut found,
                    format!("{branch}/{what}:{name}"),
                    format!("{what} {name}"),
                    line.to_string(),
                );
            }
            // the header of the parameters: 2 is the one with variables that hold numbers or angles
            ("[parameters]", ["parameters", "1" | "2"]) => {}
            ("[steps]", ["tip", _]) => put(
                &mut found,
                format!("{branch}/tip"),
                "active steps".into(),
                line.to_string(),
            ),
            ("[steps]", ["step", _, name, op, rest @ ..]) => {
                let id = match rest.first() {
                    Some(id) if looks_like_id(id) => (*id).to_string(),
                    _ => format!("{op}:{name}"),
                };
                steps.push(id.clone());
                put(
                    &mut found,
                    format!("{branch}/step:{id}"),
                    format!("step {} ({op})", unescape(name)),
                    words[1..].join(" "),
                );
            }
            ("[board]", ["hole", id, name, ..]) => put(
                &mut found,
                format!("{branch}/board-hole:{id}"),
                format!("board hole {name}"),
                line.to_string(),
            ),
            ("[board]", ["thickness" | "tallest" | "place" | "point", ..]) => put(
                &mut found,
                format!("{branch}/board"),
                "board".into(),
                line.to_string(),
            ),
            _ => return Err(Unread::Text),
        }
    }
    out.append(&mut found);
    Ok(steps)
}

/// The files of the board branch that are compared object by object, with the part of the model each one holds.
const BOARD_FILES: [(&str, &str); 2] = [("board.json", "board"), ("schematic.json", "schematic")];

/// The objects of `board.json` or `schematic.json` of the branch `pcb`: one for each entry of every map keyed by identifiers and one for each other member.
/// `false` when the text is not a JSON object.
fn board_objects(
    branch: &str,
    part: &str,
    data: &[u8],
    out: &mut BTreeMap<String, Object>,
) -> bool {
    let Ok(serde_json::Value::Object(model)) = serde_json::from_slice(data) else {
        return false;
    };
    for (member, value) in &model {
        match value.as_object() {
            Some(map) if map.keys().all(|key| looks_like_id(key)) => {
                for (id, entry) in map {
                    let name = entry
                        .get("refdes")
                        .or_else(|| entry.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or(id);
                    put(
                        out,
                        format!("{branch}/{part}.{member}:{id}"),
                        format!("{part} {member} {name}"),
                        entry.to_string(),
                    );
                }
            }
            _ => put(
                out,
                format!("{branch}/{part}.{member}"),
                format!("{part} {member}"),
                value.to_string(),
            ),
        }
    }
    true
}

/// The next line of `bytes` from `pos`, without its end.
fn line<'a>(bytes: &'a [u8], pos: &mut usize) -> Option<&'a str> {
    let rest = bytes.get(*pos..)?;
    let end = rest.iter().position(|b| *b == b'\n')?;
    *pos += end + 1;
    std::str::from_utf8(&rest[..end]).ok()
}

/// The objects of a project file of PHOENIX-CAD (`PHOENIX-CAD-PROJECT 1`), under the branch `branch`, and what is known of its mechanical
/// design when it has one.
pub fn cad_objects(
    branch: &str,
    bytes: &[u8],
    out: &mut BTreeMap<String, Object>,
) -> Result<Option<Mechanical>, &'static str> {
    let mut design = None;
    let mut pos = 0;
    if line(bytes, &mut pos) != Some("PHOENIX-CAD-PROJECT 1") {
        return Err("not a PHOENIX-CAD project of version 1");
    }
    while pos < bytes.len() {
        let head = line(bytes, &mut pos).ok_or("a domain header is cut short")?;
        let words: Vec<&str> = head.split(' ').collect();
        let ["domain", name, _, len] = words.as_slice() else {
            return Err("a domain header cannot be read");
        };
        let len: usize = len.parse().map_err(|_| "a domain length is not a number")?;
        let data = pos
            .checked_add(len)
            .and_then(|end| bytes.get(pos..end))
            .ok_or("a domain is cut short")?;
        pos += len;
        if bytes.get(pos) != Some(&b'\n') {
            return Err("a domain does not end with a line end");
        }
        pos += 1;
        let value = match std::str::from_utf8(data) {
            Ok(text) if text.len() <= MAX_PLAIN => text.trim_end().to_string(),
            _ => format!("sha256:{}", hex(&Sha256::digest(data))),
        };
        let mut label = format!("domain {name}");
        if *name == "mechanical" {
            let read = mechanical(branch, data, out);
            let unread = read.as_ref().err().copied();
            design = Some(Mechanical {
                block: value.clone(),
                unread,
                steps: read.unwrap_or_default(),
            });
            if unread.is_none() {
                continue;
            }
            label = format!("{label}, {AS_ONE_BLOCK}");
        }
        put(out, format!("{branch}/domain:{name}"), label, value);
    }
    Ok(design)
}

fn io(path: &Path, source: std::io::Error) -> HistoryError {
    HistoryError::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn project_error(path: &Path, why: impl std::fmt::Display) -> HistoryError {
    HistoryError::Project {
        path: path.to_path_buf(),
        why: why.to_string(),
    }
}

/// A regular file of at most `limit` bytes.
fn read_bytes(path: &Path, limit: u64) -> Result<Vec<u8>, HistoryError> {
    let meta = std::fs::metadata(path).map_err(|e| io(path, e))?;
    if !meta.is_file() {
        return Err(io(
            path,
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "it is not a regular file"),
        ));
    }
    let mut out = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| io(path, e))?
        .take(limit.saturating_add(1))
        .read_to_end(&mut out)
        .map_err(|e| io(path, e))?;
    if out.len() as u64 > limit {
        return Err(HistoryError::TooLarge { what: "input file" });
    }
    Ok(out)
}

/// A record of a branch without its content hash, which the files already tell.
fn record_text<T: serde::Serialize>(record: &T) -> Option<String> {
    let mut value = serde_json::to_value(record).ok()?;
    value.as_object_mut()?.remove("content_hash");
    Some(value.to_string())
}

/// The branches that both revisions have and whose records differ besides the content hash.
pub fn records_that_differ<'a>(before: &Revision, after: &'a Revision) -> Vec<&'a str> {
    after
        .records
        .iter()
        .filter(|(branch, record)| {
            before
                .records
                .get(*branch)
                .is_some_and(|old| old != *record)
        })
        .map(|(branch, _)| branch.as_str())
        .collect()
}

/// One operation for each design whose steps kept in both revisions are now in another order.
fn step_order_changes(before: &Revision, after: &Revision) -> Vec<Change> {
    let mut out = Vec::new();
    for (branch, new) in &after.mechanical {
        let Some(old) = before.mechanical.get(branch) else {
            continue;
        };
        let now: std::collections::BTreeSet<&str> = new.steps.iter().map(String::as_str).collect();
        let was: std::collections::BTreeSet<&str> = old.steps.iter().map(String::as_str).collect();
        let first: Vec<&str> = old
            .steps
            .iter()
            .map(String::as_str)
            .filter(|id| now.contains(id))
            .collect();
        let second: Vec<&str> = new
            .steps
            .iter()
            .map(String::as_str)
            .filter(|id| was.contains(id))
            .collect();
        if first != second {
            out.push(Change {
                kind: CHANGED_KIND.into(),
                object: format!("{branch}/step-order"),
                summary: "changed the order of the steps".into(),
                before: Some(first.join(" ")),
                after: Some(second.join(" ")),
            });
        }
    }
    out
}

fn read_suite(path: &Path, config: &Config) -> Result<Revision, HistoryError> {
    let meta = std::fs::metadata(path).map_err(|e| io(path, e))?;
    if !meta.is_file() {
        return Err(project_error(path, "it is not a regular file"));
    }
    let options = OpenOptions::default();
    let mut project = Project::open(path, &options).map_err(|e| project_error(path, e))?;
    let mut out = Revision::default();
    let branches: Vec<_> = project.branches().cloned().collect();
    for branch in branches {
        let id = branch.id.clone();
        let program = branch
            .record
            .as_ref()
            .map_or_else(String::new, |r| format!("{} {}", r.app, r.format));
        put(
            &mut out.objects,
            format!("branch:{id}"),
            format!("branch {id}"),
            program,
        );
        if let Some(text) = branch.record.as_ref().and_then(record_text) {
            out.records.insert(id.clone(), text);
        }
        if branch.is_encrypted() {
            put(
                &mut out.objects,
                format!("{id}/encrypted"),
                format!("encrypted content of {id}"),
                format!("sha256:{}", branch.hash),
            );
            continue;
        }
        for (name, info) in &branch.files {
            if name == "branch.json" {
                continue;
            }
            if id == "cad" && name == CAD_PROJECT && info.size <= config.max_file_bytes {
                let bytes = project
                    .read_entry(&id, name)
                    .map_err(|e| project_error(path, e))?;
                let design = cad_objects(&id, &bytes, &mut out.objects)
                    .map_err(|why| project_error(path, why))?;
                if let Some(design) = design {
                    out.mechanical.insert(id.clone(), design);
                }
                continue;
            }
            let part = BOARD_FILES
                .iter()
                .find(|(file, _)| id == "pcb" && name == file)
                .map(|(_, part)| *part);
            if let Some(part) = part.filter(|_| info.size <= config.max_file_bytes) {
                let bytes = project
                    .read_entry(&id, name)
                    .map_err(|e| project_error(path, e))?;
                if board_objects(&id, part, &bytes, &mut out.objects) {
                    continue;
                }
            }
            put(
                &mut out.objects,
                format!("{id}/file:{name}"),
                format!("file {name} of {id}"),
                format!("sha256:{}", info.sha256),
            );
        }
    }
    if !project.audit_entries().is_empty() {
        let mut container =
            Container::open_path(path, &options.spec).map_err(|e| project_error(path, e))?;
        let bytes = container
            .read_limited(eh3d_project::AUDIT_LOG, config.max_audit_bytes)
            .map_err(|e| project_error(path, e))?;
        out.log = String::from_utf8_lossy(&bytes)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(str::to_string)
            .collect();
    }
    Ok(out)
}

/// Read a revision: a `.eh3d` project, a `.phoenixproj` file, or `-` for nothing at all.
pub fn read(path: &str, config: &Config) -> Result<Revision, HistoryError> {
    if path == "-" {
        return Ok(Revision::default());
    }
    let path = Path::new(path);
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("eh3d"))
    {
        return read_suite(path, config);
    }
    let bytes = read_bytes(path, config.max_file_bytes)?;
    let mut out = Revision::default();
    let design =
        cad_objects("cad", &bytes, &mut out.objects).map_err(|why| project_error(path, why))?;
    if let Some(design) = design {
        out.mechanical.insert("cad".into(), design);
    }
    Ok(out)
}

/// A kind of operation made of the action a program wrote in its log.
fn program_kind(action: &str) -> String {
    let word: String = action
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
        .take(32)
        .collect();
    if word.is_empty() {
        "program-action".into()
    } else {
        format!("program-{word}")
    }
}

/// The saves and signatures that the log of `after` has and the log of `before` does not.
fn program_changes(before: &Revision, after: &Revision) -> Vec<Change> {
    let mut old: BTreeMap<&str, usize> = BTreeMap::new();
    for line in &before.log {
        *old.entry(line.as_str()).or_insert(0) += 1;
    }
    let mut out = Vec::new();
    for line in &after.log {
        if let Some(count) = old.get_mut(line.as_str()).filter(|c| **c > 0) {
            *count -= 1;
            continue;
        }
        let value: serde_json::Value = serde_json::from_str(line).unwrap_or_default();
        let text = |key: &str| value.get(key).and_then(|v| v.as_str()).unwrap_or("");
        let branch = match text("branch") {
            "" => "project".to_string(),
            id => id.to_string(),
        };
        let words = [text("app"), text("app_version"), text("action"), text("at")];
        let summary = words
            .iter()
            .filter(|w| !w.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        out.push(Change {
            kind: program_kind(text("action")),
            object: format!("branch:{branch}"),
            summary,
            before: None,
            after: Some(line.clone()),
        });
    }
    out
}

/// Whether an object is one of those a mechanical design of `branch` is read into.
fn is_mechanical(branch: &str, id: &str) -> bool {
    let Some(rest) = id.strip_prefix(branch).and_then(|r| r.strip_prefix('/')) else {
        return false;
    };
    let kind = rest.split(':').next().unwrap_or(rest);
    matches!(
        kind,
        "base" | "variable" | "parameter" | "step" | "tip" | "board" | "board-hole"
    )
}

/// The objects of `revision` as they are compared with `other`: a mechanical design that `other` could not read object by object is one object
/// here too, so that nothing of it is told as added or removed only because of the way it was read.
fn comparable<'a>(revision: &'a Revision, other: &Revision) -> Cow<'a, BTreeMap<String, Object>> {
    let mut objects = Cow::Borrowed(&revision.objects);
    for (branch, theirs) in &other.mechanical {
        let Some(mine) = revision.mechanical.get(branch) else {
            continue;
        };
        if mine.unread.is_some() || theirs.unread.is_none() {
            continue;
        }
        let owned = objects.to_mut();
        owned.retain(|id, _| !is_mechanical(branch, id));
        owned.insert(
            format!("{branch}/domain:mechanical"),
            Object {
                label: format!("domain mechanical, {AS_ONE_BLOCK}"),
                value: mine.block.clone(),
            },
        );
    }
    objects
}

/// The operations that take `before` to `after`, in the order they are recorded: what was created, what changed, what the programs logged and,
/// last, what was deleted (so that nothing is referred to after its deletion). The same two revisions always give the same list.
pub fn changes(before: &Revision, after: &Revision, config: &Config) -> Vec<Change> {
    let mut created = Vec::new();
    let mut changed = Vec::new();
    let mut deleted = Vec::new();
    let (old_objects, new_objects) = (comparable(before, after), comparable(after, before));
    for (id, new) in new_objects.iter() {
        match old_objects.get(id) {
            None => created.push(Change {
                kind: config.create_kind.clone(),
                object: id.clone(),
                summary: format!("added {}", new.label),
                before: None,
                after: Some(new.value.clone()),
            }),
            Some(old) if old.value != new.value => changed.push(Change {
                kind: CHANGED_KIND.into(),
                object: id.clone(),
                summary: format!("changed {}", new.label),
                before: Some(old.value.clone()),
                after: Some(new.value.clone()),
            }),
            Some(_) => {}
        }
    }
    for (id, old) in old_objects.iter() {
        if !new_objects.contains_key(id) {
            deleted.push(Change {
                kind: config.delete_kind.clone(),
                object: id.clone(),
                summary: format!("removed {}", old.label),
                before: Some(old.value.clone()),
                after: None,
            });
        }
    }
    created.append(&mut changed);
    created.append(&mut step_order_changes(before, after));
    created.append(&mut program_changes(before, after));
    created.append(&mut deleted);
    created
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(steps: &str, extra: &str) -> Vec<u8> {
        let mech = format!("mechanical 1\n[parameters]\nparameters 1\nbase wall 2000000\nvariable width 60\nparam inner_width variable width\n[steps]\ntip 1\n{steps}[board]\nthickness 1\npoint 0 0\npoint 1 0\nhole 018bcfe5-6800-7001-8000-000000000001 H1 1 1 1\n");
        format!(
            "PHOENIX-CAD-PROJECT 1\ndomain mechanical critical {}\n{mech}\n{extra}",
            mech.len()
        )
        .into_bytes()
    }

    fn revision(bytes: &[u8]) -> Revision {
        let mut out = Revision::default();
        cad_objects("cad", bytes, &mut out.objects).unwrap();
        out
    }

    const STEP: &str =
        "step 0 usb%20port add-hole 018bcfe5-6800-700a-8000-00000000000a usb front 1 2 3 plain\n";

    #[test]
    fn a_step_keeps_its_identity_when_it_is_renamed() {
        let a = revision(&project(STEP, ""));
        let b = revision(&project(&STEP.replace("usb%20port", "usb-c"), ""));
        let list = changes(&a, &b, &Config::default());
        assert_eq!(list.len(), 1, "{list:?}");
        assert_eq!(list[0].kind, CHANGED_KIND);
        assert_eq!(
            list[0].object,
            "cad/step:018bcfe5-6800-700a-8000-00000000000a"
        );
        assert_eq!(list[0].summary, "changed step usb-c (add-hole)");
    }

    #[test]
    fn added_and_removed_objects_are_created_and_deleted_and_the_board_is_one_object() {
        let a = revision(&project(STEP, ""));
        let b = revision(&project(
            "step 0 lid set-lid auto:1\n",
            "domain units optional 5\nmm 2\n\n",
        ));
        let list = changes(&a, &b, &Config::default());
        let of = |kind: &str| -> Vec<&str> {
            list.iter()
                .filter(|c| c.kind == kind)
                .map(|c| c.object.as_str())
                .collect()
        };
        assert_eq!(
            of("object-created"),
            ["cad/domain:units", "cad/step:set-lid:lid"]
        );
        assert_eq!(
            of("object-deleted"),
            ["cad/step:018bcfe5-6800-700a-8000-00000000000a"]
        );
        assert!(of(CHANGED_KIND).is_empty(), "{list:?}");
        assert_eq!(
            a.objects["cad/board"].value,
            "thickness 1\npoint 0 0\npoint 1 0"
        );
        assert_eq!(list.last().unwrap().kind, "object-deleted");
    }

    #[test]
    fn a_project_cut_at_any_place_is_an_error_or_fewer_objects_and_never_a_panic() {
        let bytes = project(STEP, "");
        for end in 0..bytes.len() {
            let mut out = BTreeMap::new();
            let result = cad_objects("cad", &bytes[..end], &mut out);
            assert!(result.is_err() || out.is_empty(), "cut at {end}");
        }
        let mut out = BTreeMap::new();
        assert!(cad_objects(
            "cad",
            b"PHOENIX-CAD-PROJECT 1\ndomain a optional 18446744073709551615\n",
            &mut out
        )
        .is_err());
    }

    #[test]
    fn a_part_of_a_board_that_moves_is_a_change_of_that_part_only() {
        let part = "018bcfe5-6800-7001-8000-000000000001";
        let other = "018bcfe5-6800-7002-8000-000000000002";
        let board = |x: u32| {
            format!(
                r#"{{"name":"b","components":{{"{part}":{{"refdes":"R1","at":{{"x_nm":{x},"y_nm":0}}}},"{other}":{{"refdes":"R2"}}}},"vias":{{}}}}"#
            )
        };
        let read = |text: String| {
            let mut out = Revision::default();
            assert!(board_objects(
                "pcb",
                "board",
                text.as_bytes(),
                &mut out.objects
            ));
            out
        };
        let list = changes(&read(board(1)), &read(board(2)), &Config::default());
        assert_eq!(list.len(), 1, "{list:?}");
        assert_eq!(list[0].kind, CHANGED_KIND);
        assert_eq!(list[0].object, format!("pcb/board.components:{part}"));
        assert_eq!(list[0].summary, "changed board components R1");
        let mut out = BTreeMap::new();
        for bad in ["", "[1]", "{", "3"] {
            assert!(
                !board_objects("pcb", "board", bad.as_bytes(), &mut out),
                "{bad}"
            );
        }
        assert!(out.is_empty());
    }

    #[test]
    fn only_the_new_lines_of_the_log_are_program_operations() {
        let line = |at: &str| {
            format!("{{\"action\":\"save\",\"app\":\"cad\",\"app_version\":\"0.2.2\",\"at\":\"{at}\",\"branch\":\"cad\"}}")
        };
        let a = Revision {
            log: vec![line("T1")],
            ..Revision::default()
        };
        let b = Revision {
            log: vec![line("T1"), line("T2"), line("T2")],
            ..Revision::default()
        };
        let list = changes(&a, &b, &Config::default());
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].kind, "program-save");
        assert_eq!(list[0].object, "branch:cad");
        assert_eq!(list[0].summary, "cad 0.2.2 save T2");
        assert!(changes(&b, &b, &Config::default()).is_empty());
        assert_eq!(program_kind("Sign!\n"), "program-ign");
        assert_eq!(program_kind(""), "program-action");
    }
}
