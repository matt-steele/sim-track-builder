//! Unit tests for the parent module.
use super::*;

/// Tolerance for exact-arithmetic results.
const EPS: f64 = 1e-9;
/// Lap length of the test circuit, metres.
const LAP: f64 = 1000.0;

/// Six anchors round a 1 km lap: a hill, a banked dip and back down.
fn hilly() -> ElevationBaseline {
    let anchors = [
        ElevationAnchor::level(500.0, -2.0),
        ElevationAnchor::level(0.0, 0.0),
        ElevationAnchor::level(150.0, 6.0),
        ElevationAnchor::level(300.0, 6.0),
        ElevationAnchor {
            s: 650.0,
            left_m: -1.0,
            right_m: -3.0,
        },
        ElevationAnchor::level(850.0, 1.0),
    ];
    ElevationBaseline::new(&anchors, Ends::Periodic { period: LAP }).unwrap()
}

#[test]
fn level_anchors_set_both_edges() {
    // A linked point is the same height at both edges.
    let a = ElevationAnchor::level(12.0, 3.5);
    assert_eq!((a.s, a.left_m, a.right_m), (12.0, 3.5, 3.5));
}

#[test]
fn passes_through_each_anchor_and_keeps_them_in_lap_order() {
    // Anchors are sorted, and each edge meets its anchor's height exactly.
    let b = hilly();
    let order: Vec<f64> = b.anchors().iter().map(|a| a.s).collect();
    assert_eq!(order, vec![0.0, 150.0, 300.0, 500.0, 650.0, 850.0]);
    for a in b.anchors() {
        let section = b.section(a.s);
        assert!((section.left_m - a.left_m).abs() < EPS);
        assert!((section.right_m - a.right_m).abs() < EPS);
    }
    // The plateau between two 6 m anchors stays level.
    assert!((b.section(225.0).left_m - 6.0).abs() < EPS);
    assert!(b.section_slope(225.0).left_m.abs() < EPS);
    // Climbing towards the plateau the slope is positive.
    assert!(b.section_slope(75.0).right_m > 0.0);
}

#[test]
fn no_anchors_is_level_at_zero_and_one_is_level_at_its_height() {
    // Both degenerate cases are flat roads.
    let lap = Ends::Periodic { period: LAP };
    let none = ElevationBaseline::new(&[], lap).unwrap();
    assert_eq!(none.section(40.0), Section::default());
    assert_eq!(none.section_slope(40.0), Section::default());
    assert_eq!(none.dirty_range(SurfaceEdit::Elevation(0)), LapRange::Empty);
    let one = ElevationBaseline::new(&[ElevationAnchor::level(10.0, 7.0)], lap).unwrap();
    assert_eq!(one.section(900.0), Section::level(7.0));
    assert_eq!(one.dirty_range(SurfaceEdit::Elevation(0)), LapRange::Whole);
}

#[test]
fn refuses_bad_anchors() {
    // Duplicates and anchors off the lap are refused by the curve.
    let lap = Ends::Periodic { period: LAP };
    let twice = [
        ElevationAnchor::level(5.0, 1.0),
        ElevationAnchor::level(5.0, 2.0),
    ];
    assert_eq!(
        ElevationBaseline::new(&twice, lap),
        Err(CurveError::Duplicate)
    );
    let off = [ElevationAnchor::level(LAP + 1.0, 1.0)];
    assert_eq!(
        ElevationBaseline::new(&off, lap),
        Err(CurveError::BadPeriod)
    );
}

#[test]
fn dirty_range_reaches_two_anchors_each_way_and_wraps() {
    // Anchor 2 (300 m) affects 0 m to 650 m; anchor 0 wraps back to 650 m.
    let b = hilly();
    assert_eq!(
        b.dirty_range(SurfaceEdit::Elevation(2)),
        LapRange::Span {
            from: 0.0,
            to: 650.0
        }
    );
    let wrap = b.dirty_range(SurfaceEdit::Elevation(0));
    assert_eq!(
        wrap,
        LapRange::Span {
            from: 650.0,
            to: 300.0
        }
    );
    assert!(wrap.contains(900.0) && wrap.contains(100.0) && !wrap.contains(400.0));
    assert_eq!(b.dirty_range(SurfaceEdit::Elevation(9)), LapRange::Empty);
    // Profile slices are not this surface's business.
    assert_eq!(b.dirty_range(SurfaceEdit::Profile(0)), LapRange::Empty);
}

#[test]
fn moving_an_anchor_changes_nothing_outside_its_dirty_range() {
    // Raise anchor 2 by 3 m and compare the curves away from it.
    let before = hilly();
    let mut anchors = before.anchors().to_vec();
    anchors[2].left_m += 3.0;
    anchors[2].right_m += 3.0;
    let after = ElevationBaseline::new(&anchors, Ends::Periodic { period: LAP }).unwrap();
    let dirty = before.dirty_range(SurfaceEdit::Elevation(2));
    for k in 0..200 {
        let s = f64::from(k) * 5.0;
        if !dirty.contains(s) {
            assert!(
                (before.section(s).left_m - after.section(s).left_m).abs() < EPS,
                "{s}"
            );
        }
    }
}

#[test]
fn open_sections_hold_their_ends_and_reach_them_from_near_ends() {
    // On an open section the first anchors' edits reach back to the start.
    let anchors: Vec<_> = (0..6)
        .map(|k| ElevationAnchor::level(f64::from(k) * 100.0, f64::from(k)))
        .collect();
    let b = ElevationBaseline::new(&anchors, Ends::Clamped).unwrap();
    assert_eq!(b.section(-50.0), Section::level(0.0));
    assert_eq!(b.section(900.0), Section::level(5.0));
    assert_eq!(
        b.dirty_range(SurfaceEdit::Elevation(1)),
        LapRange::Span {
            from: f64::NEG_INFINITY,
            to: 300.0
        }
    );
    assert_eq!(
        b.dirty_range(SurfaceEdit::Elevation(4)),
        LapRange::Span {
            from: 200.0,
            to: f64::INFINITY
        }
    );
    assert_eq!(
        b.dirty_range(SurfaceEdit::Elevation(2)),
        LapRange::Span {
            from: 0.0,
            to: 400.0
        }
    );
}

#[test]
fn reach_covers_the_whole_lap_with_few_anchors() {
    // With four anchors on a closed lap, every segment depends on each one.
    let anchors: Vec<_> = (0..4)
        .map(|k| ElevationAnchor::level(f64::from(k) * 200.0, 1.0))
        .collect();
    let b = ElevationBaseline::new(&anchors, Ends::Periodic { period: LAP }).unwrap();
    assert_eq!(b.dirty_range(SurfaceEdit::Elevation(1)), LapRange::Whole);
}
