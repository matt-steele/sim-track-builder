//! Unit tests for the least-bend line through chicanes (T-072).

use crate::line::test_support::{chicane, layout, line, straight};

/// The tightest radius of the default line through a chicane of `restriction`.
fn tightest_radius(restriction: f64) -> f64 {
    let l = layout(
        vec![
            straight(Some(100.0)),
            chicane(restriction),
            straight(Some(100.0)),
        ],
        false,
    );
    1.0 / line(&l)
        .points
        .iter()
        .map(|p| p.curvature.abs())
        .fold(0.0, f64::max)
}

#[test]
fn threads_an_open_chicane_almost_straight_and_bends_more_as_it_tightens() {
    let (open, medium, tight) = (
        tightest_radius(0.0),
        tightest_radius(0.5),
        tightest_radius(1.0),
    );
    assert!(open > 100.0, "open {open}");
    assert!(medium < open && tight < medium);
}

#[test]
fn keeps_every_handle_on_the_line() {
    let l = layout(
        vec![straight(Some(100.0)), chicane(1.0), straight(Some(100.0))],
        false,
    );
    let line = line(&l);
    assert_eq!(line.handles.len(), 4);
    for h in &line.handles {
        let near = crate::line::test_support::offset_near(&line, h.track_s);
        assert!((near - h.offset_m).abs() < 0.2, "{}", h.id);
    }
}

#[test]
fn a_chicane_at_the_very_start_runs_from_the_first_row() {
    // With no point before the first apex, the span starts at row 0 and the line still forms.
    let l = layout(vec![chicane(0.5), straight(Some(5.0))], false);
    let line = line(&l);
    assert!(line.points.iter().all(|p| p.offset_m.is_finite()));
}
