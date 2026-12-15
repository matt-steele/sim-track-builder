//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document, timed automatically.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A line `id` half way along element `element`.
fn line(id: &str, element: &str) -> SectorLine {
    SectorLine::new(id, Station::new(element, 0.5))
}

#[test]
fn a_new_document_is_timed_automatically() {
    let doc = document();
    assert_eq!(doc.sector_lines(), None);
    assert_eq!(doc.next_sector_number(), 1);
}

#[test]
fn take_reads_good_lists_and_leaves_bad_ones_as_extras() {
    let mut extras = Map::new();
    extras.insert(SECTOR_LINES_FIELD.to_owned(), json!([line("s1", "e2")]));
    assert_eq!(
        take_sector_lines(&mut extras, &ids()),
        Some(vec![line("s1", "e2")])
    );
    assert!(!extras.contains_key(SECTOR_LINES_FIELD));
    // An empty list is the user's choice of one sector, not automatic.
    extras.insert(SECTOR_LINES_FIELD.to_owned(), json!([]));
    assert_eq!(take_sector_lines(&mut extras, &ids()), Some(Vec::new()));
    assert_eq!(take_sector_lines(&mut Map::new(), &ids()), None);
    // Unreadable, too many, repeated ids, or off this track: kept as read.
    for bad in [
        json!("lines"),
        json!([line("s1", "e1"), line("s2", "e2"), line("s3", "e3")]),
        json!([line("s1", "e1"), line("s1", "e2")]),
        json!([line("s1", "x9")]),
    ] {
        let mut extras = Map::new();
        extras.insert(SECTOR_LINES_FIELD.to_owned(), bad.clone());
        assert_eq!(take_sector_lines(&mut extras, &ids()), None);
        assert_eq!(extras[SECTOR_LINES_FIELD], bad);
    }
}

#[test]
fn saves_round_trip_and_automatic_leaves_the_field_out() {
    let mut doc = document();
    let text = doc.to_file_text("t", "2026-12-15T00:00:00Z");
    assert!(!text.contains(SECTOR_LINES_FIELD));
    doc.add_sector_line(Station::new("e3", 0.25)).unwrap();
    let text = doc.to_file_text("t", "2026-12-15T00:00:00Z");
    let opened = open_file(&text).unwrap();
    assert_eq!(opened.sector_lines(), doc.sector_lines());
    // A list emptied by the user stays empty, not automatic.
    doc.remove_sector_line("s1").unwrap();
    let opened = open_file(&doc.to_file_text("t", "2026-12-15T00:00:00Z")).unwrap();
    assert_eq!(opened.sector_lines(), Some(&[][..]));
}

#[test]
fn set_checks_the_whole_list_and_none_is_automatic() {
    let mut doc = document();
    doc.set_sector_lines(Some(vec![line("s1", "e1")])).unwrap();
    assert!(doc.set_sector_lines(Some(vec![line("s1", "zz")])).is_err());
    assert_eq!(doc.sector_lines(), Some(&[line("s1", "e1")][..]));
    doc.set_sector_lines(None).unwrap();
    assert_eq!(doc.sector_lines(), None);
}

#[test]
fn add_numbers_lines_and_stops_at_two() {
    let mut doc = document();
    assert_eq!(doc.add_sector_line(Station::new("e1", 0.5)).unwrap(), "s1");
    assert_eq!(doc.add_sector_line(Station::new("e3", 0.5)).unwrap(), "s2");
    assert!(doc.add_sector_line(Station::new("e2", 0.5)).is_err());
    assert_eq!(doc.sector_lines().unwrap().len(), 2);
    // Off the track is refused too.
    doc.remove_sector_line("s1").unwrap();
    assert!(doc.add_sector_line(Station::new("e9", 0.5)).is_err());
    assert_eq!(doc.next_sector_number(), 3);
}

#[test]
fn move_and_remove_need_a_known_line() {
    let mut doc = document();
    assert!(doc.move_sector_line("s1", Station::new("e1", 0.1)).is_err());
    assert!(doc.remove_sector_line("s1").is_err());
    let id = doc.add_sector_line(Station::new("e1", 0.5)).unwrap();
    doc.move_sector_line(&id, Station::new("e2", 0.1)).unwrap();
    assert_eq!(doc.sector_lines().unwrap()[0].at, Station::new("e2", 0.1));
    assert!(doc.move_sector_line(&id, Station::new("e2", 2.0)).is_err());
    assert!(doc.remove_sector_line("s7").is_err());
    doc.remove_sector_line(&id).unwrap();
    assert_eq!(doc.sector_lines(), Some(&[][..]));
}

#[test]
fn removing_an_element_drops_its_lines() {
    let mut doc = document();
    doc.add_sector_line(Station::new("e2", 0.5)).unwrap();
    doc.add_sector_line(Station::new("e3", 0.5)).unwrap();
    doc.drop_sector_lines_on(1);
    assert_eq!(doc.sector_lines().unwrap(), &[line("s2", "e3")]);
    // Automatic timing has nothing to drop.
    let mut auto = document();
    auto.drop_sector_lines_on(1);
    assert_eq!(auto.sector_lines(), None);
}

#[test]
fn reversing_keeps_each_line_in_place() {
    let mut doc = document();
    doc.add_sector_line(Station::new("e2", 0.25)).unwrap();
    doc.reverse_sector_lines();
    assert_eq!(doc.sector_lines().unwrap()[0].at, Station::new("e2", 0.75));
}
