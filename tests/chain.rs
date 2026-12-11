// =============================================================================
// EH3D-DESIGN-HISTORY - tests/chain.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The chain of a history under pressure, with a fixed seed: whatever is changed in an operation is found, a comparison mirrors, the halving finds the first bad
//! operation for every place it can be, and a file cut anywhere is an error and never a panic.

use eh3d_design_history::config::Config;
use eh3d_design_history::{Code, Entry, History, HistoryError};

/// A small generator with a fixed seed, so a failure can be repeated.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const KINDS: [&str; 4] = [
    "object-created",
    "component-moved",
    "net-modified",
    "property-set",
];
const OBJECTS: [&str; 4] = ["c1", "c2", "n7", "board"];

fn append_random(history: &mut History, rng: &mut Seeded) {
    let kind = KINDS[rng.below(4) as usize];
    let object = OBJECTS[rng.below(4) as usize];
    let before = (rng.below(2) == 0).then(|| format!("b{}", rng.below(5)));
    let after = (rng.below(2) == 0).then(|| format!("a{}", rng.below(5)));
    history
        .append(
            kind,
            object,
            &format!("step {}", rng.below(100)),
            before.as_deref(),
            after.as_deref(),
        )
        .unwrap();
}

fn random_history(rng: &mut Seeded, length: usize) -> History {
    let mut history = History::default();
    for _ in 0..length {
        append_random(&mut history, rng);
    }
    history
}

fn config() -> Config {
    Config::default()
}

#[test]
fn a_history_built_by_appending_is_always_clean() {
    let mut rng = Seeded(0x41_5EED_0001);
    for round in 0..100 {
        let length = rng.below(30) as usize;
        let history = random_history(&mut rng, length);
        assert!(history.check(&config()).is_empty(), "round {round}");
        for (index, entry) in history.entries.iter().enumerate() {
            assert_eq!(entry.seq, index as u64 + 1);
            assert_eq!(entry.hash, entry.expected_hash());
        }
    }
}

#[test]
fn changing_any_field_of_any_operation_is_found() {
    let mut rng = Seeded(0x41_5EED_0002);
    let history = random_history(&mut rng, 12);
    for index in 0..history.entries.len() {
        for field in 0..8 {
            let mut changed = history.clone();
            let e: &mut Entry = &mut changed.entries[index];
            match field {
                0 => e.seq += 1,
                1 => e.parent.push('0'),
                2 => e.kind.push('x'),
                3 => e.object.push('x'),
                4 => e.summary.push('x'),
                5 => e.before = Some(format!("{}x", e.before.clone().unwrap_or_default())),
                6 => e.after = Some(format!("{}x", e.after.clone().unwrap_or_default())),
                _ => e.hash = "0".repeat(64),
            }
            let findings = changed.check(&config());
            assert!(
                findings.iter().any(|f| f.code == Code::BrokenChain),
                "operation {index}, field {field}"
            );
        }
    }
}

#[test]
fn removing_swapping_or_repeating_an_operation_is_found() {
    let mut rng = Seeded(0x41_5EED_0003);
    let history = random_history(&mut rng, 10);
    for index in 0..history.entries.len() {
        let mut removed = history.clone();
        removed.entries.remove(index);
        // the last one can be removed and leave a valid shorter history
        if index + 1 < history.entries.len() {
            assert!(!removed.check(&config()).is_empty(), "removing {index}");
        } else {
            assert!(removed.check(&config()).is_empty());
        }
    }
    for index in 0..history.entries.len() - 1 {
        let mut swapped = history.clone();
        swapped.entries.swap(index, index + 1);
        assert!(!swapped.check(&config()).is_empty(), "swapping {index}");
    }
    let mut repeated = history.clone();
    let copy = repeated.entries[3].clone();
    repeated.entries.insert(4, copy);
    assert!(!repeated.check(&config()).is_empty());
}

#[test]
fn a_reference_to_a_deleted_object_is_told_once_for_each_use_and_creating_it_again_clears_it() {
    let mut h = History::default();
    h.append("object-created", "c1", "", None, None).unwrap();
    h.append("object-deleted", "c1", "", None, None).unwrap();
    for _ in 0..3 {
        h.append("component-moved", "c1", "", None, None).unwrap();
    }
    let told = h
        .check(&config())
        .iter()
        .filter(|f| f.code == Code::DeletedReference)
        .count();
    assert_eq!(told, 3);
    h.append("object-created", "c1", "", None, None).unwrap();
    h.append("component-moved", "c1", "", None, None).unwrap();
    let told = h
        .check(&config())
        .iter()
        .filter(|f| f.code == Code::DeletedReference)
        .count();
    assert_eq!(told, 3, "nothing is told after it was created again");
    // another object is not affected
    h.append("component-moved", "c2", "", None, None).unwrap();
    assert_eq!(
        h.check(&config())
            .iter()
            .filter(|f| f.code == Code::DeletedReference)
            .count(),
        3
    );
}

#[test]
fn an_operation_without_a_kind_or_an_object_cannot_be_appended() {
    let mut h = History::default();
    for (kind, object) in [
        ("", "c1"),
        ("moved", ""),
        ("  ", "c1"),
        ("moved", "\t "),
        ("", ""),
    ] {
        assert!(matches!(
            h.append(kind, object, "", None, None),
            Err(HistoryError::BadEntry)
        ));
    }
    assert!(h.entries.is_empty());
}

#[test]
fn a_state_that_points_nowhere_or_has_no_name_is_found() {
    let mut rng = Seeded(0x41_5EED_0004);
    let mut h = random_history(&mut rng, 5);
    let real = h.entries[2].hash.clone();
    h.name_state("released", &real);
    assert!(h.check(&config()).is_empty());
    h.name_state("lost", &"f".repeat(64));
    assert!(h
        .check(&config())
        .iter()
        .any(|f| f.code == Code::UnknownState));
    h.states.remove("lost");
    h.name_state("", &real);
    assert!(h.check(&config()).iter().any(|f| f.code == Code::BadState));
}

#[test]
fn the_comparison_of_two_histories_that_share_a_start_mirrors_when_swapped() {
    let mut rng = Seeded(0x41_5EED_0005);
    for round in 0..100 {
        let length = rng.below(8) as usize;
        let base = random_history(&mut rng, length);
        let mut a = base.clone();
        let mut b = base.clone();
        for _ in 0..rng.below(5) {
            append_random(&mut a, &mut rng);
        }
        for _ in 0..rng.below(5) {
            append_random(&mut b, &mut rng);
        }
        let (ab, ba) = (a.compare(&b), b.compare(&a));
        assert_eq!(ab.common, ba.common, "round {round}");
        assert!(ab.common >= base.entries.len(), "round {round}");
        assert_eq!(ab.only_a, ba.only_b, "round {round}");
        assert_eq!(ab.only_b, ba.only_a, "round {round}");
        assert_eq!(
            ab.common + ab.only_a.len(),
            a.entries.len(),
            "round {round}"
        );
        assert_eq!(
            ab.common + ab.only_b.len(),
            b.entries.len(),
            "round {round}"
        );
        let same = a.compare(&a);
        assert!(
            same.only_a.is_empty() && same.only_b.is_empty(),
            "round {round}"
        );
        assert_eq!(same.common, a.entries.len());
    }
}

#[test]
fn the_differences_of_the_named_states_are_listed_once_and_sorted() {
    let mut rng = Seeded(0x41_5EED_0006);
    let mut a = random_history(&mut rng, 4);
    let mut b = a.clone();
    a.name_state("zeta", &a.entries[0].hash.clone());
    a.name_state("alpha", &a.entries[1].hash.clone());
    b.name_state("alpha", &b.entries[2].hash.clone());
    b.name_state("same", &b.entries[0].hash.clone());
    a.name_state("same", &a.entries[0].hash.clone());
    let d = a.compare(&b);
    assert_eq!(d.states_differ, vec!["alpha", "zeta"]);
    assert_eq!(b.compare(&a).states_differ, vec!["alpha", "zeta"]);
}

#[test]
fn the_halving_finds_the_first_bad_operation_wherever_it_is() {
    let mut rng = Seeded(0x41_5EED_0007);
    for length in [1usize, 2, 3, 7, 16, 33] {
        let history = random_history(&mut rng, length);
        for first in 1..=length {
            let bad = history.first_bad(|prefix| prefix.len() >= first);
            let found = bad.unwrap_or_else(|| panic!("length {length}, first {first}"));
            assert_eq!(found.seq, first as u64, "length {length}, first {first}");
        }
        assert!(history.first_bad(|_| false).is_none());
        // a design that is bad from the very first operation
        assert_eq!(history.first_bad(|p| !p.is_empty()).unwrap().seq, 1);
    }
    assert!(History::default().first_bad(|_| true).is_none());
}

#[test]
fn the_halving_asks_few_questions() {
    let mut rng = Seeded(0x41_5EED_0008);
    let history = random_history(&mut rng, 1000);
    let asked = std::cell::Cell::new(0usize);
    let found = history.first_bad(|prefix| {
        asked.set(asked.get() + 1);
        prefix.len() >= 777
    });
    assert_eq!(found.unwrap().seq, 777);
    // one question about the whole history and about ten halvings
    assert!(asked.get() <= 12, "{} questions", asked.get());
}

#[test]
fn writing_and_reading_a_history_gives_the_same_history() {
    let mut rng = Seeded(0x41_5EED_0009);
    for round in 0..30 {
        let length = rng.below(15) as usize;
        let mut h = random_history(&mut rng, length);
        if let Some(e) = h.entries.first() {
            let hash = e.hash.clone();
            h.name_state("start", &hash);
        }
        let text = h.to_json().unwrap();
        let again = History::from_json(&text, &config()).unwrap();
        assert_eq!(again, h, "round {round}");
        assert_eq!(again.to_json().unwrap(), text, "round {round}");
    }
}

#[test]
fn a_file_cut_at_any_place_is_an_error_and_never_a_panic() {
    let mut rng = Seeded(0x41_5EED_000A);
    let mut h = random_history(&mut rng, 4);
    h.name_state("start", &h.entries[0].hash.clone());
    let text = h.to_json().unwrap();
    for cut in 0..text.len() {
        if !text.is_char_boundary(cut) {
            continue;
        }
        assert!(
            History::from_json(&text[..cut], &config()).is_err(),
            "cut at {cut}"
        );
    }
    assert!(History::from_json(&text, &config()).is_ok());
}

#[test]
fn hostile_files_are_refused() {
    let cfg = config();
    let hash = "a".repeat(64);
    let cases = [
        String::new(),
        "[]".to_string(),
        "null".to_string(),
        r#"{"entries":"x"}"#.to_string(),
        r#"{"entries":[{}]}"#.to_string(),
        r#"{"extra":1}"#.to_string(),
        // a state named twice, so one of the two would be lost
        format!(r#"{{"states":{{"a":"{hash}","a":"{hash}"}}}}"#),
        // a number where the text goes
        r#"{"entries":[{"seq":"1","parent":"","kind":"k","object":"o","hash":"h"}]}"#.to_string(),
    ];
    for text in cases {
        assert!(History::from_json(&text, &cfg).is_err(), "{text}");
    }
    // a history nested very deep is an error and not a stack overflow
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    assert!(History::from_json(&deep, &cfg).is_err());
    let deep_object = format!("{}1{}", r#"{"states":"#.repeat(5000), "}".repeat(5000));
    assert!(History::from_json(&deep_object, &cfg).is_err());
}

#[test]
fn the_limits_of_the_settings_hold_on_both_sides() {
    let mut rng = Seeded(0x41_5EED_000B);
    let h = random_history(&mut rng, 5);
    let text = h.to_json().unwrap();
    let exact = Config {
        max_entries: 5,
        ..Config::default()
    };
    assert!(History::from_json(&text, &exact).is_ok());
    let one_less = Config {
        max_entries: 4,
        ..Config::default()
    };
    assert!(matches!(
        History::from_json(&text, &one_less),
        Err(HistoryError::TooLarge { .. })
    ));
    let small = Config {
        max_file_bytes: text.len() as u64 - 1,
        ..Config::default()
    };
    assert!(matches!(
        History::from_json(&text, &small),
        Err(HistoryError::TooLarge { .. })
    ));
    let just = Config {
        max_file_bytes: text.len() as u64,
        ..Config::default()
    };
    assert!(History::from_json(&text, &just).is_ok());
    // a byte order mark in front is not part of the text
    assert!(History::from_json(&format!("\u{feff}{text}"), &Config::default()).is_ok());
}

#[test]
fn the_kinds_that_create_and_delete_come_from_the_settings() {
    let custom = Config::parse("delete_kind = removed\ncreate_kind = added\n").unwrap();
    let mut h = History::default();
    h.append("added", "c1", "", None, None).unwrap();
    h.append("removed", "c1", "", None, None).unwrap();
    h.append("component-moved", "c1", "", None, None).unwrap();
    assert!(h
        .check(&custom)
        .iter()
        .any(|f| f.code == Code::DeletedReference));
    // with the default words the same history has nothing to tell
    assert!(h.check(&Config::default()).is_empty());
}
