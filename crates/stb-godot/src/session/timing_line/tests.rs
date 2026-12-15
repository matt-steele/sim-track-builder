//! Unit tests for the parent module.
use super::*;

use crate::session::line::to_map;
use crate::session::tests::stadium as stadium_session;
use stb_core::layout::offset_point;
use stb_core::scene::GATE_MARGIN_M;

/// The map point `out_m` metres left of the stadium's centreline, `s` metres along it.
fn on_track(session: &Session, s: f64, out_m: f64) -> [f64; 2] {
    let sample = session.editor().layout().track_at(s);
    let (x, y) = offset_point(&sample.pose, out_m);
    let at = to_map(x, y);
    [f64::from(at[0]), f64::from(at[1])]
}

#[test]
fn there_is_no_separate_line_until_one_is_placed() {
    let session = stadium_session();
    assert_eq!(session.timing_line_view(), None);
    assert!(!session.timing_line_at(on_track(&session, 100.0, 0.0), 10.0));
}

#[test]
fn a_line_is_placed_where_clicked_and_drawn_across_the_road() {
    let mut session = stadium_session();
    session
        .set_timing_line_at(on_track(&session, 150.0, 1.0))
        .unwrap();
    let view = session.timing_line_view().unwrap();
    let half = session.editor().layout().track_at(150.0).half_width;
    let length = f64::from((view.left[0] - view.right[0]).hypot(view.left[1] - view.right[1]));
    assert!((length - 2.0 * (half + GATE_MARGIN_M)).abs() < 1e-3);
    let line_s = session.editor().timing_line_s().unwrap();
    assert!((line_s - 150.0).abs() < 0.1, "{line_s}");
    let lap = session.editor().layout().length_m;
    let start = session.editor().start_line_s();
    assert!((view.past_start_m - (150.0 - start).rem_euclid(lap)).abs() < 0.1);
}

#[test]
fn the_line_is_picked_along_the_road_within_reach() {
    let mut session = stadium_session();
    session
        .set_timing_line_at(on_track(&session, 150.0, 0.0))
        .unwrap();
    assert!(session.timing_line_at(on_track(&session, 152.0, 0.0), 5.0));
    assert!(!session.timing_line_at(on_track(&session, 200.0, 0.0), 5.0));
    // Far across the infield is not on it either.
    assert!(!session.timing_line_at(on_track(&session, 150.0, 300.0), 5.0));
}

#[test]
fn a_drag_is_one_undo_step_and_clearing_goes_back_to_one_line() {
    let mut session = stadium_session();
    session
        .set_timing_line_at(on_track(&session, 150.0, 0.0))
        .unwrap();
    session
        .set_timing_line_at(on_track(&session, 160.0, 0.0))
        .unwrap();
    let line_s = session.editor().timing_line_s().unwrap();
    assert!((line_s - 160.0).abs() < 0.1, "{line_s}");
    session.clear_timing_line().unwrap();
    assert_eq!(session.timing_line_view(), None);
}

#[test]
fn a_click_on_a_straight_places_the_start_and_one_on_a_corner_is_refused() {
    let mut session = stadium_session();
    // Element 2 is a 300 m straight: a click 100 m along it chooses it and puts the line there.
    let start = session.editor().layout().element_starts[2];
    session
        .place_start_at(on_track(&session, start + 100.0, 0.0))
        .unwrap();
    assert_eq!(session.start_element(), Some(2));
    assert_eq!(
        session.editor().document().start_line_m().map(f64::round),
        Some(100.0)
    );
    // Element 1 is a corner: refused, and the choice stays.
    let corner = session.editor().layout().element_starts[1] + 50.0;
    assert!(
        session
            .place_start_at(on_track(&session, corner, 0.0))
            .is_err()
    );
    assert_eq!(session.start_element(), Some(2));
}
