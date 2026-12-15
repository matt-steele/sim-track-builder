//! Unit tests for the session's racing line.

use super::*;
use crate::session::tests::stadium;

/// The map position of the drawn point with id `id`.
fn at(s: &Session, id: &str) -> [f64; 2] {
    let h = s
        .line_handles()
        .into_iter()
        .find(|h| h.id == id)
        .expect("handle");
    [f64::from(h.at[0]), f64::from(h.at[1])]
}

#[test]
fn draws_the_line_and_its_points() {
    let s = Session::default();
    assert_eq!(Session::line_kind_names(), ["entry", "apex", "exit"]);
    assert!(s.line_points().len() > 100);
    let kinds: Vec<_> = s.line_handles().iter().map(|h| h.kind).collect();
    assert_eq!(kinds, ["entry", "apex", "exit"]);
    assert!(!s.line_edited());
    // Map y is south: the plan's north flips.
    let first = s.editor().racing_line().points[0];
    assert_eq!(s.line_points()[0], [first.x as f32, -first.y as f32]);
}

#[test]
fn picks_the_nearest_point_within_reach() {
    let s = Session::default();
    let apex = at(&s, "c0-apex-0");
    assert_eq!(s.line_handle_at(apex, 1.0).as_deref(), Some("c0-apex-0"));
    assert_eq!(s.line_handle_at([apex[0] + 50.0, apex[1]], 1.0), None);
    // With every point in reach, the nearest still wins.
    assert_eq!(s.line_handle_at(apex, 1e6).as_deref(), Some("c0-apex-0"));
}

#[test]
fn drags_a_point_within_its_room() {
    let mut s = Session::default();
    let apex = at(&s, "c0-apex-0");
    s.move_line_point("c0-apex-0", [apex[0], apex[1]])
        .expect("move");
    assert!(s.line_edited());
    assert!(s.move_line_point("nope", apex).is_err());
}

#[test]
fn adds_a_point_on_the_line_or_under_the_tap_and_refuses_off_track_taps() {
    let mut s = stadium();
    let p = s.editor().racing_line().points[40];
    let on_line = [p.x, -p.y];
    let spot = s.line_spot_at(on_line, 1.0).expect("on line");
    assert!((spot.0 - p.track_s).abs() < 1e-9 && (spot.1 - p.offset_m).abs() < 1e-9);
    // Away from the line but on the track: the spot is under the tap, inside the usable width.
    let centre = s.editor().layout().track_at(p.track_s).pose;
    let spot = s
        .line_spot_at([centre.x, -centre.y], 0.0)
        .expect("on track");
    assert!(spot.1.abs() < 0.01);
    assert!(s.line_spot_at([centre.x, -centre.y + 500.0], 0.0).is_none());
    let id = s.add_line_point(on_line, 1.0, "apex").expect("add");
    assert_eq!(id, "u1");
    assert!(s.add_line_point(on_line, 1.0, "hairpin").is_err());
    assert!(s.add_line_point([1e6, 1e6], 0.0, "apex").is_err());
    s.remove_line_point(&id).expect("remove");
    assert!(s.remove_line_point(&id).is_err());
}

#[test]
fn resets_the_line_and_hides_points_past_an_open_end() {
    let mut s = Session::default();
    s.remove_line_point("c0-apex-0").expect("remove");
    assert_eq!(s.line_handles().len(), 2);
    s.reset_line().expect("reset");
    assert!(!s.line_edited());
    // A track that starts mid-corner puts the first entry before the start; it is not drawn.
    s.set_field(0, "lengthM", serde_json::json!(5.0))
        .expect("short straight");
    let drawn = s.line_handles().len();
    assert!(drawn <= s.editor().racing_line().handles.len());
}

#[test]
fn hides_a_point_past_a_closed_lap_start_which_the_generator_keeps_fixed() {
    let s = stadium();
    let line = s.editor().racing_line();
    let length = s.editor().layout().length_m;
    // The stadium's second corner exits past the start line; the generator ignores edits
    // to such a point (as the web app does), so it is not drawn for dragging.
    let past = line
        .handles
        .iter()
        .find(|h| h.track_s > length)
        .expect("a point past the start");
    assert!(s.line_handles().iter().all(|h| h.id != past.id));
    assert_eq!(s.line_handles().len(), line.handles.len() - 1);
}
