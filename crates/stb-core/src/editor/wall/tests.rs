//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::layout::build_layout;
use crate::pit::test_support::{ids, stadium, stadium_spec};
use crate::wall::{DEFAULT_OFFSET_M, MAX_OFFSET_M};

/// The gap new walls get in these tests, metres.
const GAP_M: f64 = DEFAULT_OFFSET_M;

/// The stadium document with no walls.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A concrete wall `id` on the left of the first straight, `from` to `to` along it.
fn wall(id: &str, from: f64, to: f64) -> Wall {
    Wall::new(
        id,
        WallKind::Concrete,
        Side::Left,
        Station::new("e1", from),
        Station::new("e1", to),
    )
}

/// Adds a concrete wall on the left of the first straight; returns its id.
fn add(doc: &mut Document, from: f64, to: f64) -> String {
    let ends = (Station::new("e1", from), Station::new("e1", to));
    doc.add_wall((WallKind::Concrete, Side::Left), ends, GAP_M, &stadium())
        .unwrap()
}

#[test]
fn take_walls_reads_good_walls_and_leaves_bad_ones_as_extras() {
    let mut extras = Map::new();
    extras.insert(WALL_FIELD.to_owned(), json!([wall("w1", 0.1, 0.5)]));
    assert_eq!(take_walls(&mut extras, &ids()), vec![wall("w1", 0.1, 0.5)]);
    assert!(!extras.contains_key(WALL_FIELD));
    assert!(take_walls(&mut Map::new(), &ids()).is_empty());
    // Unreadable, a repeated id, a bad value or a missing element: kept as read.
    let mut tall = wall("w1", 0.1, 0.5);
    tall.height_m = 99.0;
    let mut lost = wall("w1", 0.1, 0.5);
    lost.end.element = "e9".into();
    for bad in [
        json!("walls"),
        json!([wall("w1", 0.1, 0.5), wall("w1", 0.6, 0.9)]),
        json!([tall]),
        json!([lost]),
    ] {
        let mut extras = Map::new();
        extras.insert(WALL_FIELD.to_owned(), bad.clone());
        assert!(take_walls(&mut extras, &ids()).is_empty());
        assert_eq!(extras[WALL_FIELD], bad);
    }
}

#[test]
fn set_walls_checks_the_whole_list() {
    let mut doc = document();
    assert!(doc.walls().is_empty());
    let twice = vec![wall("w1", 0.1, 0.2), wall("w1", 0.3, 0.4)];
    assert!(doc.set_walls(twice).is_err());
    assert!(doc.walls().is_empty());
    doc.set_walls(vec![wall("w1", 0.1, 0.2)]).unwrap();
    assert_eq!(doc.walls().len(), 1);
}

#[test]
fn walls_survive_saving_and_reopening() {
    let mut doc = document();
    add(&mut doc, 0.1, 0.4);
    add(&mut doc, 0.5, 0.9);
    let text = doc.to_file_text("walls", "2026-12-15T00:00:00Z");
    let back = open_file(&text).unwrap();
    assert_eq!(back.walls(), doc.walls());
    // No walls: no field at all.
    let plain = document().to_file_text("plain", "2026-12-15T00:00:00Z");
    assert!(!plain.contains(&format!("\"{WALL_FIELD}\"")));
}

#[test]
fn add_wall_numbers_ids_and_refuses_bad_walls() {
    let mut doc = document();
    assert_eq!(add(&mut doc, 0.1, 0.4), "w1");
    assert_eq!(add(&mut doc, 0.5, 0.9), "w2");
    doc.remove_wall("w1").unwrap();
    // Ids go past the largest in use.
    assert_eq!(add(&mut doc, 0.1, 0.2), "w3");
    let w = &doc.walls()[0];
    assert_eq!((w.offset_m, w.height_m), (DEFAULT_OFFSET_M, 1.0));
    // Too short: refused, nothing added.
    let ends = (Station::new("e1", 0.5), Station::new("e1", 0.5));
    let open = {
        let mut spec = stadium_spec();
        spec.closed = false;
        build_layout(&spec).unwrap()
    };
    assert!(
        doc.add_wall((WallKind::Armco, Side::Right), ends, GAP_M, &open)
            .is_err()
    );
    assert_eq!(doc.walls().len(), 2);
}

#[test]
fn add_wall_stops_at_the_limit() {
    let mut doc = document();
    let many: Vec<Wall> = (1..=MAX_WALLS)
        .map(|i| wall(&format!("w{i}"), 0.1, 0.2))
        .collect();
    doc.set_walls(many).unwrap();
    let ends = (Station::new("e1", 0.1), Station::new("e1", 0.2));
    let refused = doc.add_wall((WallKind::Concrete, Side::Left), ends, GAP_M, &stadium());
    assert!(refused.unwrap_err().to_string().contains("at most"));
}

#[test]
fn edits_change_one_wall_and_refuse_bad_values() {
    let (mut doc, layout) = (document(), stadium());
    let id = add(&mut doc, 0.1, 0.4);
    doc.set_wall_kind(&id, WallKind::CatchFence, &layout)
        .unwrap();
    assert_eq!(
        doc.walls()[0].height_m,
        WallKind::CatchFence.default_height_m()
    );
    doc.set_wall_side(&id, Side::Right, &layout).unwrap();
    doc.set_wall_height(&id, 2.5, &layout).unwrap();
    doc.set_wall_offset(&id, 6.0, &layout).unwrap();
    doc.move_wall_end(&id, WallEnd::Start, Station::new("e1", 0.2), &layout)
        .unwrap();
    doc.move_wall_end(&id, WallEnd::End, Station::new("e2", 0.5), &layout)
        .unwrap();
    let w = doc.walls()[0].clone();
    assert_eq!((w.side, w.height_m, w.offset_m), (Side::Right, 2.5, 6.0));
    assert_eq!((w.start.fraction, w.end.element.as_str()), (0.2, "e2"));
    // Refused edits change nothing.
    assert!(doc.set_wall_height(&id, 0.0, &layout).is_err());
    assert!(doc.set_wall_offset(&id, -2.0, &layout).is_err());
    assert!(doc.set_wall_height("w9", 1.0, &layout).is_err());
    let off = Station::new("e9", 0.5);
    assert!(doc.move_wall_end(&id, WallEnd::End, off, &layout).is_err());
    assert_eq!(doc.walls()[0], w);
    assert!(doc.remove_wall("w9").is_err());
}

#[test]
fn a_wall_that_fits_cannot_be_folded_but_a_broken_one_can_be_mended() {
    let (mut doc, layout) = (document(), stadium());
    // The left side is inside the hairpin e2.
    let ends = (Station::new("e2", 0.1), Station::new("e2", 0.9));
    let id = doc
        .add_wall((WallKind::Concrete, Side::Left), ends, GAP_M, &layout)
        .unwrap();
    assert!(doc.set_wall_offset(&id, MAX_OFFSET_M, &layout).is_err());
    // Forced into a folded place (as a layout edit could), any good value is taken.
    let mut walls = doc.walls().to_vec();
    walls[0].offset_m = MAX_OFFSET_M;
    doc.set_walls(walls).unwrap();
    doc.set_wall_height(&id, 2.0, &layout).unwrap();
    doc.set_wall_offset(&id, 1.0, &layout).unwrap();
    assert_eq!(doc.walls()[0].offset_m, 1.0);
}

#[test]
fn removing_an_element_drops_its_walls_and_reversing_keeps_them_in_place() {
    let mut doc = document();
    add(&mut doc, 0.1, 0.4);
    let ends = (Station::new("e3", 0.1), Station::new("e3", 0.4));
    doc.add_wall((WallKind::Armco, Side::Right), ends, GAP_M, &stadium())
        .unwrap();
    doc.reverse_walls();
    assert_eq!(doc.walls()[0].side, Side::Right);
    assert!((doc.walls()[0].start.fraction - 0.6).abs() < 1e-12);
    doc.remove(0).unwrap();
    assert_eq!(doc.walls().len(), 1);
    assert_eq!(doc.walls()[0].start.element, "e3");
}

#[test]
fn add_wall_takes_its_gap_and_refuses_a_bad_one() {
    let mut doc = document();
    let ends = (Station::new("e1", 0.1), Station::new("e1", 0.4));
    doc.add_wall(
        (WallKind::TyreWall, Side::Right),
        ends.clone(),
        7.5,
        &stadium(),
    )
    .unwrap();
    assert_eq!(doc.walls()[0].offset_m, 7.5);
    assert!(
        doc.add_wall((WallKind::TyreWall, Side::Right), ends, -1.0, &stadium())
            .is_err()
    );
    assert_eq!(doc.walls().len(), 1);
}

#[test]
fn layers_are_set_on_a_metal_barrier_and_dropped_when_the_kind_changes() {
    let mut doc = document();
    let id = add(&mut doc, 0.2, 0.8);
    // A concrete wall refuses layers.
    assert!(doc.set_wall_layers(&id, (1, false), &stadium()).is_err());
    doc.set_wall_kind(&id, WallKind::Armco, &stadium()).unwrap();
    doc.set_wall_layers(&id, (2, true), &stadium()).unwrap();
    let w = &doc.walls()[0];
    assert_eq!((w.layers, w.ad), (2, true));
    assert!(doc.set_wall_layers(&id, (4, false), &stadium()).is_err());
    assert!(doc.set_wall_layers("w99", (1, false), &stadium()).is_err());
    // Another kind has no layers.
    doc.set_wall_kind(&id, WallKind::Concrete, &stadium())
        .unwrap();
    let w = &doc.walls()[0];
    assert_eq!((w.layers, w.ad), (0, false));
}
