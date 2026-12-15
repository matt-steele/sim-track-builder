//! Unit tests for the parent module.
use super::*;

use crate::session::tests::stadium as stadium_session;

/// The map point `out_m` metres left of the stadium's centreline, `s` metres along it.
fn on_track(session: &Session, s: f64, out_m: f64) -> [f64; 2] {
    let sample = session.editor().layout().track_at(s);
    let (x, y) = offset_point(&sample.pose, out_m);
    let at = to_map(x, y);
    [f64::from(at[0]), f64::from(at[1])]
}

#[test]
fn a_new_track_is_timed_automatically_with_no_lines_to_draw() {
    let session = stadium_session();
    assert!(session.sectors_automatic());
    assert!(session.sector_views().is_empty());
    assert_eq!(Session::max_sector_lines(), 2);
    assert_eq!(Session::min_sector_gap_m(), MIN_GATE_GAP_M);
}

#[test]
fn lines_are_added_where_clicked_and_drawn_gate_to_gate() {
    let mut session = stadium_session();
    let id = session
        .add_sector_line_at(on_track(&session, 150.0, 2.0))
        .unwrap();
    assert!(!session.sectors_automatic());
    let views = session.sector_views();
    assert_eq!(views.len(), 1);
    let view = &views[0];
    assert_eq!((view.id.as_str(), view.number), (id.as_str(), 1));
    assert!((view.s - 150.0).abs() < 0.1, "{}", view.s);
    // Its ends are the gate markers, a margin outside each edge.
    let half = session.editor().layout().track_at(150.0).half_width;
    let length = f64::from((view.left[0] - view.right[0]).hypot(view.left[1] - view.right[1]));
    assert!((length - 2.0 * (half + GATE_MARGIN_M)).abs() < 1e-3);
}

#[test]
fn lines_are_numbered_along_the_layout() {
    let mut session = stadium_session();
    let later = session
        .add_sector_line_at(on_track(&session, 500.0, 0.0))
        .unwrap();
    let earlier = session
        .add_sector_line_at(on_track(&session, 100.0, 0.0))
        .unwrap();
    let views = session.sector_views();
    assert_eq!(
        (views[0].id.as_str(), views[0].number),
        (earlier.as_str(), 1)
    );
    assert_eq!((views[1].id.as_str(), views[1].number), (later.as_str(), 2));
    // A third is refused.
    let third = session.add_sector_line_at(on_track(&session, 300.0, 0.0));
    assert!(third.unwrap_err().contains("at most 2"));
}

#[test]
fn a_line_is_picked_near_it_on_the_road_only() {
    let mut session = stadium_session();
    let id = session
        .add_sector_line_at(on_track(&session, 150.0, 0.0))
        .unwrap();
    assert_eq!(
        session.sector_at(on_track(&session, 151.0, 3.0), 2.0),
        Some(id)
    );
    // Too far along, or out in the grass beside it.
    assert_eq!(session.sector_at(on_track(&session, 160.0, 0.0), 2.0), None);
    assert_eq!(
        session.sector_at(on_track(&session, 150.0, 40.0), 2.0),
        None
    );
}

#[test]
fn a_line_near_the_lap_end_is_picked_across_the_start() {
    let mut session = stadium_session();
    let lap = session.editor().layout().length_m;
    let id = session
        .add_sector_line_at(on_track(&session, lap - 0.5, 0.0))
        .unwrap();
    assert_eq!(
        session.sector_at(on_track(&session, 0.5, 0.0), 2.0),
        Some(id)
    );
}

#[test]
fn lines_are_dragged_removed_and_reset() {
    let mut session = stadium_session();
    let id = session
        .add_sector_line_at(on_track(&session, 100.0, 0.0))
        .unwrap();
    session
        .move_sector_line(&id, on_track(&session, 120.0, 4.0))
        .unwrap();
    assert!((session.sector_views()[0].s - 120.0).abs() < 0.1);
    assert!(session.move_sector_line("s9", [0.0, 0.0]).is_err());
    assert!(session.remove_sector_line("s9").is_err());
    session.remove_sector_line(&id).unwrap();
    assert!(session.sector_views().is_empty() && !session.sectors_automatic());
    session.use_automatic_sectors().unwrap();
    assert!(session.sectors_automatic());
}

#[test]
fn the_nearest_of_two_close_lines_is_picked() {
    let mut session = stadium_session();
    let first = session
        .add_sector_line_at(on_track(&session, 150.0, 0.0))
        .unwrap();
    let second = session
        .add_sector_line_at(on_track(&session, 152.0, 0.0))
        .unwrap();
    assert_eq!(
        session.sector_at(on_track(&session, 150.5, 0.0), 3.0),
        Some(first)
    );
    assert_eq!(
        session.sector_at(on_track(&session, 151.8, 0.0), 3.0),
        Some(second)
    );
}

#[test]
fn a_layout_without_elements_is_named_in_the_error() {
    assert_eq!(no_elements(), "the track has no elements");
}

#[test]
fn lines_report_their_distance_from_the_timing_line_and_number_by_it() {
    let mut session = stadium_session();
    let lap = session.editor().layout().length_m;
    let start = session.editor().start_line_s();
    session
        .add_sector_line_at(on_track(&session, 150.0, 0.0))
        .unwrap();
    let from_start = session.sector_views()[0].from_timing_m;
    assert!((from_start - (150.0 - start).rem_euclid(lap)).abs() < 0.1);
    // A separate timing line 40 m before it makes the line 40 m from the timing line.
    session
        .set_timing_line_at(on_track(&session, 110.0, 0.0))
        .unwrap();
    let from_timing = session.sector_views()[0].from_timing_m;
    assert!((from_timing - 40.0).abs() < 0.2, "{from_timing}");
}

#[test]
fn add_automatic_sectors_makes_two_numbered_lines_a_third_apart() {
    let mut session = stadium_session();
    session.add_automatic_sectors().unwrap();
    assert!(!session.sectors_automatic());
    let views = session.sector_views();
    let lap = session.editor().layout().length_m;
    assert_eq!(views.len(), 2);
    assert_eq!((views[0].number, views[1].number), (1, 2));
    assert!((views[0].from_timing_m - lap / 3.0).abs() < 0.1);
    assert!((views[1].from_timing_m - 2.0 * lap / 3.0).abs() < 0.1);
}
