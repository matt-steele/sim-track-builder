//! Unit tests for the default entry, apex and exit points.

use super::*;
use crate::line::test_support::{MARGIN_M, chicane, layout, left, one_corner, straight};

/// A control point of `kind` at `track_s` on `side`.
fn point(kind: HandleKind, track_s: f64, side: f64) -> ControlPoint {
    ControlPoint {
        kind,
        corner_index: 0,
        complex_index: 0,
        track_s,
        side,
    }
}

/// The kinds of the default points on `l`.
fn kinds(l: &Layout) -> Vec<HandleKind> {
    default_control_points(l, MARGIN_M)
        .iter()
        .map(|p| p.kind)
        .collect()
}

#[test]
fn a_corner_gets_outside_inside_outside() {
    let l = one_corner();
    let points = default_control_points(&l, MARGIN_M);
    assert_eq!(
        kinds(&l),
        [HandleKind::Entry, HandleKind::Apex, HandleKind::Exit]
    );
    assert_eq!(
        points.iter().map(|p| p.side).collect::<Vec<_>>(),
        [-1.0, 1.0, -1.0]
    );
    // The entry turns in before the corner and the exit unwinds after it.
    assert!(points[0].track_s < l.corners[0].start_s && points[2].track_s > l.corners[0].end_s);
    assert!(
        default_control_points(
            &layout(vec![straight(None), straight(None)], false),
            MARGIN_M
        )
        .is_empty()
    );
}

#[test]
fn corners_close_together_form_one_complex() {
    use crate::layout::{CornerSpec, ElementSpec, TurnDirection};
    // 8 m wide track: a 15 m straight is under two widths; 40 m leaves room to get back to the outside.
    let right = ElementSpec::Corner(CornerSpec {
        ..crate::line::test_support::corner(TurnDirection::Right)
    });
    let track = |gap| {
        layout(
            vec![
                straight(None),
                left(),
                straight(Some(gap)),
                right.clone(),
                straight(None),
            ],
            false,
        )
    };
    assert_eq!(
        corner_complexes(&track(15.0)),
        [Complex { first: 0, last: 1 }]
    );
    assert_eq!(kinds(&track(15.0)).len(), 4);
    assert_eq!(corner_complexes(&track(40.0)).len(), 2);
    assert_eq!(kinds(&track(40.0)).len(), 6);
    // A chicane and the corner right after it are one complex too.
    let l = layout(
        [
            vec![straight(None)],
            chicane(),
            vec![left(), straight(None)],
        ]
        .concat(),
        false,
    );
    assert_eq!(
        kinds(&l),
        [
            HandleKind::Entry,
            HandleKind::Apex,
            HandleKind::Apex,
            HandleKind::Apex,
            HandleKind::Exit
        ]
    );
}

#[test]
fn crowded_exits_and_entries_merge_or_drop() {
    let exit = point(HandleKind::Exit, 10.0, -1.0);
    // Far enough apart: both stay.
    assert_eq!(
        resolve_crowding(exit.clone(), point(HandleKind::Entry, 13.0, 1.0)).len(),
        2
    );
    // Opposite outsides: both go.
    assert!(resolve_crowding(exit.clone(), point(HandleKind::Entry, 11.0, 1.0)).is_empty());
    // Same outside: one point halfway.
    let merged = resolve_crowding(exit, point(HandleKind::Entry, 11.0, -1.0));
    assert_eq!(
        (merged.len(), merged[0].track_s, merged[0].kind),
        (1, 10.5, HandleKind::Exit)
    );
}

#[test]
fn sharp_swings_ease_toward_the_centreline() {
    let points = [
        point(HandleKind::Apex, 0.0, 1.0),
        point(HandleKind::Apex, 4.0, -1.0),
        point(HandleKind::Apex, 100.0, -1.0),
    ];
    let eased = limit_swings(&points, |_| 3.0);
    // 6 m of swing over 4 m allows 0.15 × 16 / 5.77 m: both ends shrink by the same factor.
    let f = MAX_SWING_CURVATURE * 16.0 / SMOOTHERSTEP_PEAK_BEND / 6.0;
    assert!((eased[0].side - f).abs() < 1e-12 && (eased[1].side + f).abs() < 1e-12);
    // A same-side span leaves the third point alone.
    assert_eq!(eased[2].side, -1.0);
    assert_eq!((sign(0.0), sign(-2.0), sign(3.0)), (0, -1, 1));
}
