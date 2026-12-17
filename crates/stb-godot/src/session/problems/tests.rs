//! Unit tests for the parent module.
use super::*;
use crate::session::tests::stadium;
use stb_core::editor::ProblemKind;

/// A kerb problem at 120 m round the lap, with a place on the map.
fn kerb_problem() -> Problem {
    Problem {
        kind: ProblemKind::Kerb,
        id: "k11".to_owned(),
        message: "kerb k11 ends before it starts".to_owned(),
        lap_m: Some(120.0),
        at: Some([3.0, 4.0]),
    }
}

#[test]
fn a_refusal_gains_the_places_to_look() {
    let text = with_places("While building the track: bad", &[kerb_problem()]);
    assert_eq!(
        text,
        "While building the track: bad. Where to look: kerb k11 ends before it starts (about 120 m round the lap)"
    );
}

#[test]
fn a_refusal_the_editor_cannot_explain_is_unchanged() {
    assert_eq!(
        with_places("While writing: disk full", &[]),
        "While writing: disk full"
    );
}

#[test]
fn several_places_are_joined() {
    let text = with_places("x", &[kerb_problem(), kerb_problem()]);
    assert_eq!(text.matches(WHERE_SEPARATOR).count(), 1);
}

#[test]
fn a_clean_session_lists_no_problems() {
    assert!(stadium().problem_views().is_empty());
}

#[test]
fn a_pit_lane_on_a_point_to_point_track_is_listed_with_its_view_fields() {
    let mut s = stadium();
    s.add_pit_lane(0).expect("pit lane");
    s.set_point_to_point(true).expect("open");
    let views = s.problem_views();
    let road = views.iter().find(|v| v.kind == "road").expect("listed");
    assert_eq!(road.id, "road");
    assert!(road.message.contains("pit lane"));
    assert!(road.at.is_some());
}
