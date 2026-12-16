//! Unit tests for the UI's words.

use super::*;
use crate::session::tests::stadium;
use serde_json::json;

#[test]
fn summaries_name_kind_and_size() {
    let mut s = Session::default();
    assert!(s.summary(0).starts_with("Straight · "));
    assert_eq!(s.summary(1), "Corner · right 120° · R 25 m");
    s.set_field(1, "direction", json!("left")).expect("left");
    assert!(s.summary(1).starts_with("Corner · left"));
    assert_eq!(s.summary(9), "");
}

#[test]
fn loop_state_reports_gap_and_closure() {
    let s = Session::default();
    let open = s.loop_state();
    assert!(!open.wanted && !open.closed && !open.can_close && open.gap_m > 1.0);
    assert!(open.gap_deg >= 0.0 && closed_deg_ok(&stadium()));
    let closed = stadium().loop_state();
    assert!(closed.wanted && closed.closed && closed.can_close && closed.gap_m < 1e-6);
    assert!(!stadium().is_point_to_point());
}

#[test]
fn loop_state_reports_a_point_to_point_track() {
    let mut s = stadium();
    s.set_point_to_point(true).expect("point-to-point");
    let state = s.loop_state();
    assert!(s.is_point_to_point() && !state.wanted && !state.closed);
    // A circuit just opened finishes where it starts, which export refuses.
    assert!(
        s.point_to_point_problem()
            .contains("finishes where it starts")
    );
    assert_eq!(stadium().point_to_point_problem(), "");
}

#[test]
fn length_rotation_and_name_read_back() {
    let mut s = Session::default();
    assert!(s.length_m() > 0.0);
    s.rotate_to_deg(30.0).expect("rotate");
    assert!((s.rotation_deg() - 30.0).abs() < 1e-9);
    assert_eq!(s.name(), "");
    assert_eq!(Session::length_field(), "lengthM");
}

/// A closed layout's ends line up in heading too.
fn closed_deg_ok(s: &Session) -> bool {
    s.loop_state().gap_deg < 1e-6
}
