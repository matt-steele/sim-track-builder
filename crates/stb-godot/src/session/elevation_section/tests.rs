//! Unit tests for the side-on elevation view's data.

use super::*;
use crate::session::tests::stadium;
use crate::session::{EDGE_BOTH, EDGE_LEFT_NAME};

/// The stadium with one point added at `s`, returning its id.
fn with_point_at(s: f64) -> (Session, String) {
    let mut session = stadium();
    let id = session.add_elevation_at_s(s).expect("add");
    (session, id)
}

#[test]
fn a_flat_track_has_a_level_section_from_start_to_end() {
    // Every sample is at 0 m; the first is at the start and the last at the length.
    let s = stadium();
    let section = s.elevation_section(40);
    assert_eq!(section.len(), 40);
    assert!(section[0].s.abs() < 1e-9);
    let length = s.editor().layout().length_m;
    assert!((section[39].s - length).abs() < 1e-9);
    assert!(
        section
            .iter()
            .all(|p| p.left_m.abs() < 1e-9 && p.centre_m.abs() < 1e-9 && p.right_m.abs() < 1e-9)
    );
    // Fewer than two samples still gives the two ends.
    assert_eq!(s.elevation_section(0).len(), 2);
}

#[test]
fn raising_a_point_lifts_the_section_and_banking_splits_the_edges() {
    // A linked raise lifts all three lines together; raising only the left edge banks
    // the road, so the left line rises above the centre and the right falls below it.
    let (mut s, id) = with_point_at(150.0);
    s.set_elevation_height(&id, EDGE_BOTH, 6.0).unwrap();
    let at = |s: &Session| {
        let section = s.elevation_section(1001);
        *section
            .iter()
            .min_by(|a, b| (a.s - 150.0).abs().total_cmp(&(b.s - 150.0).abs()))
            .unwrap()
    };
    let level = at(&s);
    assert!((level.centre_m - 6.0).abs() < 0.05);
    assert!((level.left_m - level.right_m).abs() < 1e-6);
    s.set_elevation_linked(&id, false).unwrap();
    s.set_elevation_height(&id, EDGE_LEFT_NAME, 8.0).unwrap();
    let banked = at(&s);
    assert!(banked.left_m > banked.centre_m + 0.5);
    assert!(banked.right_m < banked.centre_m - 0.5);
}

#[test]
fn element_spans_cover_the_lap_end_to_end() {
    // The stadium's four elements touch end to start, from 0 to the lap length.
    let s = stadium();
    let spans = s.element_spans();
    assert_eq!(spans.len(), 4);
    assert!(spans[0].start_s.abs() < 1e-9);
    for pair in spans.windows(2) {
        assert!((pair[0].end_s - pair[1].start_s).abs() < 1e-9);
        assert_eq!(pair[0].index + 1, pair[1].index);
    }
    let length = s.editor().layout().length_m;
    assert!((spans[3].end_s - length).abs() < 1e-9);
    // The first straight is 300 m long.
    assert!((spans[0].end_s - 300.0).abs() < 1e-6);
}

#[test]
fn the_start_line_is_shown_when_the_track_has_one() {
    // An open default layout has no start; the closed stadium places one automatically,
    // and choosing the far straight puts it there.
    assert_eq!(Session::default().start_line_s(), None);
    let mut s = stadium();
    let auto = s.start_line_s().expect("automatic start");
    assert!((0.0..=s.editor().layout().length_m).contains(&auto));
    s.set_start_element(Some(2)).expect("straight");
    let spans = s.element_spans();
    let chosen = s.start_line_s().expect("chosen start");
    assert!(chosen >= spans[2].start_s && chosen <= spans[2].end_s);
}

#[test]
fn lap_distance_wraps_a_circuit_and_clamps_an_open_track() {
    // Past the end of a circuit comes round to the start; an open track stops at its ends.
    let closed = stadium();
    let length = closed.editor().layout().length_m;
    assert!((closed.lap_distance(length + 10.0) - 10.0).abs() < 1e-9);
    assert!((closed.lap_distance(-10.0) - (length - 10.0)).abs() < 1e-9);
    let open = Session::default();
    let open_length = open.editor().layout().length_m;
    assert!(open.lap_distance(-5.0).abs() < 1e-9);
    assert!((open.lap_distance(open_length + 5.0) - open_length).abs() < 1e-9);
}

#[test]
fn adding_by_distance_keeps_the_road_height() {
    // The new point sits where asked at the current height, so nothing moves.
    let (s, id) = with_point_at(120.0);
    let views = s.elevation_points();
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].id, id);
    assert!((views[0].s - 120.0).abs() < 1e-6);
    assert!(views[0].left_m.abs() < 1e-9 && views[0].right_m.abs() < 1e-9);
}

#[test]
fn sliding_by_distance_moves_the_point_and_wraps_round_the_lap() {
    // A slide lands at the asked distance; one past the end comes round to the start.
    let (mut s, id) = with_point_at(120.0);
    s.slide_elevation_to_s(&id, 200.0).unwrap();
    assert!((s.elevation_points()[0].s - 200.0).abs() < 1e-6);
    let length = s.editor().layout().length_m;
    s.slide_elevation_to_s(&id, length + 30.0).unwrap();
    assert!((s.elevation_points()[0].s - 30.0).abs() < 1e-6);
}

#[test]
fn bad_distances_and_crowded_points_are_refused() {
    // Not-a-number distances never reach the editor; two points under 1 m apart are refused.
    let (mut s, id) = with_point_at(120.0);
    assert!(s.add_elevation_at_s(f64::NAN).is_err());
    assert!(s.slide_elevation_to_s(&id, f64::INFINITY).is_err());
    let other = s.add_elevation_at_s(300.0).expect("second point");
    assert!(s.slide_elevation_to_s(&other, 120.2).is_err());
    assert!(s.slide_elevation_to_s("nope", 50.0).is_err());
}

#[test]
fn a_slide_by_distance_is_one_undo_step() {
    // Several slides in a row of one point merge, so one undo puts it back.
    let (mut s, id) = with_point_at(120.0);
    for at in [130.0, 140.0, 150.0] {
        s.slide_elevation_to_s(&id, at).unwrap();
    }
    assert!(s.undo());
    assert!((s.elevation_points()[0].s - 120.0).abs() < 1e-6);
}
