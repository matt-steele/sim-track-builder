//! Unit tests for the parent module.
use super::super::fit::tests::StripSite;
use super::super::road::tests::straight_road;
use super::*;
use crate::scenery::{MAX_STRUCTURES, StructureKind};

/// A road long enough for poles.
fn road() -> RoadView {
    let mut road = straight_road();
    road.stations = (0..=100)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            super::super::road::Station {
                s: x,
                left: (x, 5.0),
                right: (x, -5.0),
            }
        })
        .collect();
    road.lap_m = 1_000.0;
    road.closed = true;
    road.main = (0.0, 990.0);
    road
}

/// The plan for the lighting category over `existing`.
fn lighting(existing: &[Structure], limit: usize) -> AutoPlacePlan {
    make_plan(
        &PlacementRules::default(),
        &road(),
        &StripSite { wall_m: 0.0 },
        existing,
        &[DecorCategory::Lighting],
        (0, limit),
    )
}

/// A light pole item with `origin` and `locked`.
fn pole(id: &str, origin: DecorOrigin, locked: bool) -> Structure {
    let mut item = Structure::new(id, StructureKind::LightPole, 5_000.0, 5_000.0);
    item.origin = origin;
    item.locked = locked;
    item
}

#[test]
fn a_footprint_and_a_placed_item_round_trip_through_a_structure() {
    let plan = lighting(&[], MAX_STRUCTURES);
    let item = &plan.add[0];
    assert_eq!(item.origin, DecorOrigin::Auto);
    assert_eq!(item.kind, StructureKind::LightPole);
    let rect = footprint_of(item);
    assert!((rect.centre.0 - item.x).abs() < 1e-9);
    assert!((rect.centre.1 + item.z).abs() < 1e-9);
    assert!((rect.front.0.hypot(rect.front.1) - 1.0).abs() < 1e-9);
}

#[test]
fn only_untouched_auto_items_in_the_chosen_categories_are_replaced() {
    let existing = [
        pole("s1", DecorOrigin::Auto, false),
        pole("s2", DecorOrigin::Hand, false),
        pole("s3", DecorOrigin::Auto, true),
        Structure::new("s4", StructureKind::Cone, 0.0, 0.0),
    ];
    let plan = lighting(&existing, MAX_STRUCTURES);
    assert_eq!(plan.replace, vec!["s1".to_owned()]);
    assert_eq!(plan.kept, 2);
    assert!(!plan.add.is_empty());
    let (kept, replaced, added) = plan_counts(&plan);
    assert_eq!((kept, replaced, added), (2, 1, plan.add.len()));
}

#[test]
fn a_moved_item_is_kept_and_new_ones_keep_clear_of_it() {
    let free = lighting(&[], MAX_STRUCTURES);
    let first = &free.add[0];
    let mut moved = Structure::new("s1", StructureKind::LightPole, first.x, first.z);
    moved.origin = DecorOrigin::Hand;
    let again = lighting(&[moved.clone()], MAX_STRUCTURES);
    assert!(again.replace.is_empty());
    assert!(again.add.iter().all(|a| (a.x, a.z) != (moved.x, moved.z)));
}

#[test]
fn the_track_limit_caps_what_is_added() {
    let plan = lighting(&[], 1);
    assert_eq!(plan.add.len(), 1);
    assert!(lighting(&[], 0).add.is_empty());
}

#[test]
fn a_braking_board_carries_its_distance_as_text() {
    let placed = Placed {
        rule: Rule::BrakingBoard,
        centre: (10.0, 20.0),
        front: (0.0, -1.0),
        width_m: 1.5,
        depth_m: 0.15,
        height_m: 2.0,
        text: Some("200".to_owned()),
    };
    let item = structure_of(&placed);
    assert_eq!(face_text(&item), Some("200"));
    assert!((item.z + 20.0).abs() < 1e-9);
    assert!((item.rotation_deg - 180.0).abs() < 1e-9);
    assert_eq!(
        face_text(&structure_of(&Placed {
            text: None,
            rule: Rule::LightPole,
            ..placed
        })),
        None
    );
}
