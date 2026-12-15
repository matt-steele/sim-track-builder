//! Unit tests for the side profile and usable width.

use super::*;
use crate::layout::{ElementSpec, TurnDirection};
use crate::line::contract::HandleKind;
use crate::line::test_support::{corner, layout, straight};

/// A control point at `track_s` on `side`.
fn point(track_s: f64, side: f64) -> ControlPoint {
    ControlPoint {
        kind: HandleKind::Apex,
        corner_index: 0,
        complex_index: 0,
        track_s,
        side,
    }
}

#[test]
fn eases_between_points_and_holds_outside_them() {
    assert_eq!(side_at(&[], 5.0), 0.0);
    let points = [point(10.0, -1.0), point(20.0, 1.0), point(20.0, 0.5)];
    assert_eq!(side_at(&points, 0.0), -1.0);
    assert_eq!(side_at(&points, 30.0), 0.5);
    assert!(side_at(&points, 15.0).abs() < 1e-12);
    assert!(side_at(&points, 12.0) < -0.5);
}

#[test]
fn usable_width_takes_off_the_margin_and_stays_out_of_tight_bends() {
    let tight = ElementSpec::Corner(crate::layout::CornerSpec {
        tightness: 1.0,
        width_m: 20.0,
        ..corner(TurnDirection::Left)
    });
    let l = layout(vec![straight(Some(50.0)), tight], false);
    assert_eq!(usable_half_width(&l, 25.0, 1.0), 3.0);
    assert_eq!(usable_half_width(&l, 25.0, 50.0), 0.0);
    let in_bend = l.track_at(l.length_m - 1.0);
    assert_eq!(
        usable_half_width(&l, l.length_m - 1.0, 1.0),
        0.5 / in_bend.curvature.abs()
    );
}

#[test]
fn the_envelope_is_smooth_and_never_exceeds_the_input() {
    let usable = [3.0, 3.0, 3.0, 1.0, 3.0, 3.0, 3.0, 3.0];
    let env = usable_envelope(&usable, 2);
    for (e, u) in env.iter().zip(usable) {
        assert!(*e <= u + 1e-12);
    }
    assert_eq!(
        running(&[4.0, 1.0, 2.0], 1, Window::Min),
        vec![1.0, 1.0, 1.0]
    );
    assert_eq!(
        running(&[3.0, 6.0, 9.0], 1, Window::Mean),
        vec![4.5, 6.0, 7.5]
    );
}
