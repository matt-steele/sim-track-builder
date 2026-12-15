//! Unit tests for the parent module.
use super::*;
use crate::layout::build_layout;
use crate::pit::test_support::{stadium, stadium_spec};

#[test]
fn every_corner_gets_a_stretch_on_its_outside() {
    // The stadium's two hairpins turn left, so the outside is the right edge.
    let layout = stadium();
    let stretches = default_stretches(&layout);
    assert_eq!(stretches.len(), 2);
    assert!(stretches.iter().all(|s| s.side == Side::Right));
    // The first runs from inside the turn-in to a run past the corner's exit.
    let corner = &layout.corners[0];
    assert!(stretches[0].from_s > corner.start_s && stretches[0].from_s < corner.apex_s[0]);
    assert!((stretches[0].to_s - (corner.end_s + DEFAULT_EXIT_RUN_M)).abs() < 1e-9);
}

#[test]
fn a_right_hand_corner_gets_its_stretch_on_the_left() {
    let mut layout = stadium();
    for corner in &mut layout.corners {
        corner.side = -1.0;
    }
    assert!(
        default_stretches(&layout)
            .iter()
            .all(|s| s.side == Side::Left)
    );
}

#[test]
fn a_stretch_past_the_start_line_wraps_on_a_circuit() {
    // The stadium's lap ends on a hairpin, so its exit run passes the start line.
    let layout = stadium();
    let last = default_stretches(&layout)[1];
    assert!(last.to_s < last.from_s, "the stretch should wrap");
    assert!((0.0..layout.length_m).contains(&last.to_s));
}

#[test]
fn an_open_layout_holds_stretches_to_its_ends_and_drops_short_ones() {
    // One hairpin and nothing after it: the run past its exit is cut at the end.
    let mut spec = stadium_spec();
    spec.elements.truncate(2);
    spec.closed = false;
    let layout = build_layout(&spec).expect("builds");
    let stretches = default_stretches(&layout);
    assert_eq!(stretches.len(), 1);
    assert!(stretches[0].to_s <= layout.length_m);
    // A layout that is only a straight has no corners and so no stretches.
    let mut straight = stadium_spec();
    straight.elements.truncate(1);
    straight.closed = false;
    let layout = build_layout(&straight).expect("builds");
    assert!(default_stretches(&layout).is_empty());
}

#[test]
fn the_asphalt_goes_on_top_of_the_gravel_and_is_narrower() {
    assert_eq!(DEFAULT_LAYERS[0].0, SurfaceKind::Gravel);
    assert_eq!(DEFAULT_LAYERS[1].0, SurfaceKind::Asphalt);
    assert!(DEFAULT_LAYERS[1].1 < DEFAULT_LAYERS[0].1);
}
