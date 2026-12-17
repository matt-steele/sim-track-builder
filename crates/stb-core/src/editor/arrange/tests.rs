//! Unit tests for duplicating, moving and splitting elements.

use super::*;
use crate::editor::FileMeta;
use crate::editor::elevation::ElevationPoint;
use crate::editor::profile::ProfileShape;
use crate::kerb::{Kerb, KerbProfile};
use crate::layout::build_layout;
use crate::pit::Side;
use crate::pit::test_support::{ids, stadium_spec};
use crate::timing::SectorLine;
use crate::wall::{Wall, WallKind};

/// The straights' length in the stadium, metres.
const STRAIGHT_M: f64 = crate::pit::test_support::STRAIGHT_M;

/// The stadium: straight e1, hairpin e2, straight e3, hairpin e4.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A document holding features anchored to e1 at 0.25 and 0.75.
fn featured() -> Document {
    let mut doc = document();
    let point = |id: &str, fraction: f64| ElevationPoint {
        id: id.to_owned(),
        at: Station::new("e1", fraction),
        left_m: 2.0,
        right_m: 2.0,
        linked: true,
        auto: false,
        hold_m: None,
        falloff_m: None,
    };
    doc.elevation = vec![point("h1", 0.25), point("h2", 0.75)];
    doc.kerbs = vec![Kerb {
        id: "k1".to_owned(),
        side: Side::Left,
        start: Station::new("e1", 0.25),
        end: Station::new("e2", 0.5),
        width_m: 1.0,
        height_m: 0.05,
        profile: KerbProfile::Flat,
        look: crate::kerb::KerbLook::default(),
    }];
    doc.walls = vec![Wall::new(
        "w1",
        WallKind::Concrete,
        Side::Right,
        Station::new("e1", 0.1),
        Station::new("e1", 0.9),
    )];
    doc.runoff = vec![crate::ground::RunoffArea {
        id: "a1".to_owned(),
        name: "Gravel".to_owned(),
        surface: crate::ground::SurfaceKind::Gravel,
        layer: 0,
        road: crate::ground::RoadRef::Track,
        side: Side::Left,
        start: Station::new("e1", 0.25),
        end: Station::new("e1", 0.75),
        points: vec![crate::ground::BoundaryPoint {
            at: Station::new("e1", 0.5),
            offset_m: 5.0,
            height_offset_m: 0.0,
        }],
    }];
    doc.sectors = Some(vec![SectorLine::new("s1", Station::new("e1", 0.75))]);
    doc.slices = vec![crate::editor::profile::ProfileSlice {
        id: "p1".to_owned(),
        at: Station::new("e1", 0.5),
        shape: ProfileShape::default(),
    }];
    doc
}

/// An editor holding the stadium.
fn editor() -> Editor {
    let mut editor = Editor::default();
    editor.open(document(), 0).unwrap();
    editor
}

/// The straight lengths of the first `n` elements, metres (corners read 0).
fn lengths(doc: &Document, n: usize) -> Vec<f64> {
    doc.track.elements[..n]
        .iter()
        .map(|e| match e {
            ElementSpec::Straight(_) => effective_length_m(e),
            ElementSpec::Corner(_) => 0.0,
        })
        .collect()
}

#[test]
fn a_duplicate_follows_the_original_with_a_new_id() {
    let mut doc = document();
    assert_eq!(doc.duplicate(1).unwrap(), 2);
    assert_eq!(doc.track.elements.len(), 5);
    assert_eq!(doc.track.elements[1], doc.track.elements[2]);
    assert_eq!(doc.ids()[1], "e2");
    assert_ne!(doc.ids()[2], "e2");
    assert_eq!(doc.ids()[3], "e3");
    assert!(matches!(doc.duplicate(9), Err(EditError::NoSuchElement(9))));
}

#[test]
fn duplicating_the_last_element_appends() {
    let mut doc = document();
    assert_eq!(doc.duplicate(3).unwrap(), 4);
    assert_eq!(doc.track.elements[3], doc.track.elements[4]);
}

#[test]
fn moving_an_element_takes_its_id_with_it() {
    let mut doc = document();
    doc.move_element(0, 2).unwrap();
    assert_eq!(doc.ids(), ["e2", "e3", "e1", "e4"]);
    assert!(matches!(doc.track.elements[2], ElementSpec::Straight(_)));
    doc.move_element(2, 0).unwrap();
    assert_eq!(doc.ids(), ids().as_slice());
    assert_eq!(doc.track, stadium_spec());
}

#[test]
fn moving_to_the_same_place_or_off_the_end_is_handled() {
    let mut doc = document();
    doc.move_element(1, 1).unwrap();
    assert_eq!(doc.track, stadium_spec());
    assert!(doc.move_element(4, 0).is_err());
    assert!(doc.move_element(0, 4).is_err());
}

#[test]
fn a_split_makes_two_straights_that_add_up() {
    let mut doc = document();
    assert_eq!(doc.split(0, 0.25).unwrap(), 1);
    assert_eq!(doc.track.elements.len(), 5);
    let halves = lengths(&doc, 2);
    assert!((halves[0] - STRAIGHT_M * 0.25).abs() < 1e-9);
    assert!((halves[1] - STRAIGHT_M * 0.75).abs() < 1e-9);
    assert_eq!(doc.ids()[0], "e1");
    assert_ne!(doc.ids()[1], "e1");
    assert_eq!(doc.ids()[2], "e2");
}

#[test]
fn a_split_gives_each_anchored_place_to_the_half_that_holds_it() {
    let mut doc = featured();
    doc.split(0, 0.5).unwrap();
    let second = doc.ids()[1].clone();
    // 0.25 of the whole is halfway along the first half; 0.75 is halfway along the second.
    let [first, last] = &doc.elevation[..] else {
        panic!("two points");
    };
    assert_eq!((first.at.element.as_str(), first.at.fraction), ("e1", 0.5));
    assert_eq!(
        (last.at.element.clone(), last.at.fraction),
        (second.clone(), 0.5)
    );
    // A kerb starting on the first half and ending on the next element keeps both ends' places.
    assert_eq!(doc.kerbs[0].start, Station::new("e1", 0.5));
    assert_eq!(doc.kerbs[0].end, Station::new("e2", 0.5));
    // A wall over the whole straight now spans both halves.
    assert_eq!(doc.walls[0].start, Station::new("e1", 0.2));
    assert_eq!(doc.walls[0].end, Station::new(&second, 0.8));
    assert_eq!(
        doc.sectors.as_ref().unwrap()[0].at,
        Station::new(&second, 0.5)
    );
    assert_eq!(doc.slices[0].at, Station::new("e1", 1.0));
}

#[test]
fn places_on_other_elements_do_not_move() {
    let mut doc = featured();
    doc.split(2, 0.5).unwrap();
    assert_eq!(doc.elevation[0].at, Station::new("e1", 0.25));
    assert_eq!(doc.kerbs[0].end, Station::new("e2", 0.5));
}

#[test]
fn a_split_moves_the_pit_lane_places() {
    let mut doc = document();
    doc.add_pit_lane(0).unwrap();
    let before = doc.pit.clone().unwrap();
    doc.split(0, 0.5).unwrap();
    let after = doc.pit.unwrap();
    // Every place that was on e1 is on one of the halves now.
    let halves = [doc.ids[0].as_str(), doc.ids[1].as_str()];
    for (was, now) in [
        (&before.anchor.at.station, &after.anchor.at.station),
        (&before.entry.at.station, &after.entry.at.station),
        (&before.exit.at.station, &after.exit.at.station),
    ] {
        if was.element == "e1" {
            assert!(halves.contains(&now.element.as_str()));
        } else {
            assert_eq!(was, now);
        }
    }
}

#[test]
fn a_split_is_refused_for_corners_and_short_halves() {
    let mut doc = document();
    let message = |r: Result<usize, EditError>| r.unwrap_err().to_string();
    assert!(message(doc.split(1, 0.5)).contains("only a straight"));
    for fraction in [0.0, 1.0, 0.001, 0.999, f64::NAN, -0.5, 2.0] {
        assert!(
            message(doc.split(0, fraction)).contains("at least 1 m"),
            "{fraction}"
        );
    }
    assert!(matches!(
        doc.split(9, 0.5),
        Err(EditError::NoSuchElement(9))
    ));
    assert_eq!(doc.track, stadium_spec());
}

#[test]
fn remap_stretches_a_fraction_over_its_half() {
    let mut s = Station::new("a", 0.2);
    remap(&mut s, "a", "b", 0.4);
    assert_eq!(s, Station::new("a", 0.5));
    let mut s = Station::new("a", 0.7);
    remap(&mut s, "a", "b", 0.4);
    assert_eq!(s.element, "b");
    assert!((s.fraction - 0.5).abs() < 1e-12);
    let mut s = Station::new("c", 0.7);
    remap(&mut s, "a", "b", 0.4);
    assert_eq!(s, Station::new("c", 0.7));
}

#[test]
fn the_editor_edits_are_undoable_and_keep_the_road() {
    let mut editor = editor();
    let length = editor.layout().length_m;
    editor.split_element(0, 0.5, 10).unwrap();
    assert!((editor.layout().length_m - length).abs() < 1e-6);
    assert_eq!(editor.selected(), Some(0));
    editor.duplicate_element(1, 20).unwrap();
    assert_eq!(editor.selected(), Some(2));
    editor.move_element(2, 0, 30).unwrap();
    assert_eq!(editor.selected(), Some(0));
    assert_eq!(editor.document().track.elements.len(), 6);
    for _ in 0..3 {
        assert!(editor.undo());
    }
    assert_eq!(editor.document().track, stadium_spec());
}

#[test]
fn the_editor_refuses_what_the_document_refuses() {
    let mut editor = editor();
    assert!(editor.split_element(1, 0.5, 10).is_err());
    assert!(editor.move_element(0, 9, 10).is_err());
    assert!(editor.duplicate_element(9, 10).is_err());
    // Nothing was recorded or changed.
    assert_eq!(editor.document().track, stadium_spec());
}

#[test]
fn a_move_is_rebuilt_as_a_valid_layout() {
    let mut doc = document();
    doc.move_element(3, 0).unwrap();
    assert!(build_layout(&doc.track).is_ok());
}
