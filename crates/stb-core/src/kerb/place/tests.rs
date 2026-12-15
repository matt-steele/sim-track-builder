//! Unit tests for the parent module.
use super::*;
use crate::kerb::{KerbBands, check_kerbs};
use crate::layout::{TrackSpec, build_layout, station_s};
use crate::pit::test_support::{STRAIGHT_M, ids, stadium, stadium_spec};

#[test]
fn every_corner_gets_an_apex_and_an_exit_kerb() {
    // The stadium has two left-hand hairpins: inside (left) at each apex, outside
    // (right) at each exit.
    let layout = stadium();
    let kerbs = default_kerbs(&layout, &ids(), 1);
    assert_eq!(kerbs.len(), 4);
    assert!(check_kerbs(&kerbs).is_ok());
    let ids_seen: Vec<&str> = kerbs.iter().map(|k| k.id.as_str()).collect();
    assert_eq!(ids_seen, ["k1", "k2", "k3", "k4"]);
    let sides: Vec<Side> = kerbs.iter().map(|k| k.side).collect();
    assert_eq!(sides, [Side::Left, Side::Right, Side::Left, Side::Right]);
    // The first apex kerb sits on the first hairpin and spans its apex.
    let corner = &layout.corners[0];
    let from = station_s(&kerbs[0].start, &ids(), &layout).expect("on the layout");
    let to = station_s(&kerbs[0].end, &ids(), &layout).expect("on the layout");
    assert!(from > corner.start_s && to < corner.end_s);
    assert!(from < corner.apex_s[0] && to > corner.apex_s[0]);
    // The exit kerb starts where the apex kerb ends and runs past the corner.
    let exit_to = station_s(&kerbs[1].end, &ids(), &layout).expect("on the layout");
    assert!((exit_to - (corner.end_s + EXIT_RUN_M)).abs() < 1e-6);
}

#[test]
fn numbering_starts_at_first_id() {
    let kerbs = default_kerbs(&stadium(), &ids(), 7);
    assert_eq!(kerbs[0].id, "k7");
    assert_eq!(kerbs[3].id, "k10");
}

#[test]
fn an_exit_kerb_past_the_start_line_wraps_on_a_circuit() {
    // Start the lap on the last hairpin, so its exit kerb runs past the start line.
    let mut spec = stadium_spec();
    spec.elements.rotate_right(1);
    let mut wrapped_ids = ids();
    wrapped_ids.rotate_right(1);
    let layout = build_layout(&spec).expect("builds");
    let kerbs = default_kerbs(&layout, &wrapped_ids, 1);
    let bands = KerbBands::resolve(&kerbs, &wrapped_ids, &layout).expect("resolves");
    // The first corner's exit kerb runs into the first straight (after the hairpin).
    let exit = &bands.spans[1];
    assert!(exit.length_m > EXIT_RUN_M);
    assert!(exit.length_m < STRAIGHT_M);
}

#[test]
fn an_open_layout_holds_kerbs_to_its_ends_and_drops_short_ones() {
    // One hairpin and nothing after: the exit kerb would only have half the exit
    // of the corner left, and stays inside the layout.
    let mut spec: TrackSpec = stadium_spec();
    spec.elements.truncate(2);
    spec.closed = false;
    let two: Vec<String> = ids().into_iter().take(2).collect();
    let layout = build_layout(&spec).expect("builds");
    let kerbs = default_kerbs(&layout, &two, 1);
    for k in &kerbs {
        let to = station_s(&k.end, &two, &layout).expect("on the layout");
        assert!(to <= layout.length_m + 1e-9);
    }
    // No layout corners, no kerbs; and a mismatched id list places nothing.
    assert!(default_kerbs(&layout, &[], 1).is_empty());
    let mut straight = spec.clone();
    straight.elements.truncate(1);
    let line = build_layout(&straight).expect("builds");
    assert!(default_kerbs(&line, &two[..1], 1).is_empty());
}

#[test]
fn a_slight_bend_gets_no_default_kerbs() {
    // Swap the stadium's first hairpin for a 10 degree bend: only the second hairpin
    // keeps its two kerbs.
    let mut spec = stadium_spec();
    if let crate::layout::ElementSpec::Corner(corner) = &mut spec.elements[1] {
        corner.turn_deg = MIN_CORNER_DEG - 5.0;
    }
    let layout = build_layout(&spec).expect("builds");
    assert!(layout.corners[0].turn_deg < MIN_CORNER_DEG);
    let kerbs = default_kerbs(&layout, &ids(), 1);
    assert_eq!(kerbs.len(), 2);
    let from = station_s(&kerbs[0].start, &ids(), &layout).expect("on the layout");
    assert!(from > layout.corners[1].start_s);
}
