//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium, stadium_spec};

/// The stadium document with no trims.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A left trim of 1 m on the first element at `at`.
fn left(at: f64) -> (Side, Station) {
    (Side::Left, Station::new("e1", at))
}

#[test]
fn take_reads_good_trims_and_leaves_bad_ones_as_extras() {
    let good = vec![EdgeTrim::new(Side::Left, Station::new("e1", 0.2), 1.0)];
    let mut extras = Map::new();
    extras.insert(EDGE_TRIM_FIELD.to_owned(), json!(good));
    assert_eq!(take_edge_trims(&mut extras, &ids()), good);
    assert!(!extras.contains_key(EDGE_TRIM_FIELD));
    assert!(take_edge_trims(&mut Map::new(), &ids()).is_empty());
    for bad in [
        json!("junk"),
        json!([{"side":"left","station":{"element":"zz","fraction":0.5},"trimM":1.0}]),
        json!([{"side":"left","station":{"element":"e1","fraction":0.5},"trimM":9.0}]),
        json!([{"side":"left","station":{"element":"e1","fraction":2.0},"trimM":1.0}]),
    ] {
        let mut extras = Map::new();
        extras.insert(EDGE_TRIM_FIELD.to_owned(), bad);
        assert!(take_edge_trims(&mut extras, &ids()).is_empty());
        assert!(extras.contains_key(EDGE_TRIM_FIELD));
    }
    let many = vec![good[0].clone(); crate::trim::MAX_EDGE_TRIMS + 1];
    let mut extras = Map::new();
    extras.insert(EDGE_TRIM_FIELD.to_owned(), json!(many));
    assert!(take_edge_trims(&mut extras, &ids()).is_empty());
}

#[test]
fn trims_survive_saving_and_a_plain_track_has_no_field() {
    let mut doc = document();
    doc.add_edge_trim(left(0.2), 1.0, &stadium()).unwrap();
    let text = doc.to_file_text("trims", "2026-12-19T00:00:00Z");
    assert_eq!(open_file(&text).unwrap().edge_trims(), doc.edge_trims());
    let plain = document().to_file_text("plain", "2026-12-19T00:00:00Z");
    assert!(!plain.contains(EDGE_TRIM_FIELD));
}

#[test]
fn add_place_and_remove_check_their_values() {
    let mut doc = document();
    let layout = stadium();
    assert_eq!(doc.add_edge_trim(left(0.2), 1.0, &layout).unwrap(), 0);
    assert!(doc.add_edge_trim(left(0.2), 1.0, &layout).is_err());
    assert!(doc.add_edge_trim(left(0.5), 9.0, &layout).is_err());
    doc.place_edge_trim(0, (Station::new("e1", 0.4), -1.0), &layout)
        .unwrap();
    assert_eq!(doc.edge_trims()[0].trim_m, -1.0);
    assert!(
        doc.place_edge_trim(3, (Station::new("e1", 0.4), 0.0), &layout)
            .is_err()
    );
    assert!(
        doc.place_edge_trim(0, (Station::new("e1", 0.4), 7.0), &layout)
            .is_err()
    );
    doc.remove_edge_trim(0).unwrap();
    assert!(doc.remove_edge_trim(0).is_err());
}

#[test]
fn removing_an_element_drops_its_points_and_reversing_keeps_them_in_place() {
    let mut doc = document();
    let layout = stadium();
    doc.add_edge_trim(left(0.25), 1.0, &layout).unwrap();
    doc.add_edge_trim((Side::Right, Station::new("e3", 0.5)), 1.0, &layout)
        .unwrap();
    doc.reverse_edge_trims();
    assert_eq!(doc.edge_trims()[0].side, Side::Right);
    assert!((doc.edge_trims()[0].station.fraction - 0.75).abs() < 1e-12);
    doc.remove(0).unwrap();
    assert_eq!(doc.edge_trims().len(), 1);
    assert_eq!(doc.edge_trims()[0].station.element, "e3");
}
