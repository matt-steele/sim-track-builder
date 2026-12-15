//! Unit tests for whole-layout building.

use super::*;
use crate::layout::spec::{ApexType, CornerSpec, ElementSpec, StraightSpec, TurnDirection};

/// A square circuit: four straights of `side` metres and four right 90° corners.
fn square(last_side: f64, closed: bool) -> TrackSpec {
    let mut elements = Vec::new();
    for side in [100.0, 100.0, 100.0, last_side] {
        elements.push(ElementSpec::Straight(StraightSpec {
            width_m: 10.0,
            length_m: Some(side),
        }));
        elements.push(ElementSpec::Corner(CornerSpec {
            width_m: 10.0,
            direction: TurnDirection::Right,
            tightness: 0.5,
            turn_deg: 90.0,
            radius_change: 0.0,
            width_change: 0.0,
            apex_type: ApexType::Single,
        }));
    }
    TrackSpec {
        elements,
        closed,
        ..TrackSpec::default()
    }
}

#[test]
fn empty_layouts_are_refused() {
    assert_eq!(
        build_layout(&TrackSpec::default()),
        Err(LayoutError::BadElementCount(0))
    );
    assert!(
        LayoutError::BadElementCount(0)
            .to_string()
            .contains("elements")
    );
}

#[test]
fn a_closed_square_becomes_a_centreline() {
    let layout = build_layout(&square(100.0, true)).unwrap();
    assert!(layout.closed && layout.end_gap_m() < 1e-9);
    assert_eq!(layout.element_starts.len(), 8);
    let line = layout.centreline().unwrap();
    assert!((line.length() - layout.length_m).abs() < 1e-9);
    // Exported frames are thinned to the export spacing.
    let gaps = line
        .frames()
        .windows(2)
        .map(|w| w[1].distance - w[0].distance);
    assert!(gaps.fold(0.0, f64::max) <= EXPORT_STEP_M + 1e-6);
    assert!(line.len() <= (layout.length_m / EXPORT_STEP_M).ceil() as usize + 1);
    // Driving east first: the first frame heads +X, and north maps to -Z.
    let f = &line.frames()[0];
    assert!((f.forward.x - 1.0).abs() < 1e-9);
    assert_eq!(to_world(1.0, 2.0), Vec3::new(1.0, 0.0, -2.0));
    // The same through the CentrelineSource trait.
    assert_eq!(square(100.0, true).centreline().unwrap().len(), line.len());
}

#[test]
fn a_small_gap_is_closed_and_a_large_one_is_not() {
    let near = build_layout(&square(100.5, true)).unwrap();
    assert!(near.closed && near.end_gap_m() < 1e-9);
    let far = build_layout(&square(130.0, true)).unwrap();
    assert!(!far.closed && far.end_gap_m() > 20.0);
    let err = far.centreline().unwrap_err();
    assert!(matches!(err, LayoutError::NotClosed(_)) && err.to_string().contains("close"));
    // Not asking to close leaves it open even when the ends meet.
    assert!(!build_layout(&square(100.0, false)).unwrap().closed);
}

#[test]
fn rotation_and_start_move_the_whole_layout() {
    let mut spec = square(100.0, true);
    spec.rotation_rad = Some(std::f64::consts::FRAC_PI_2);
    spec.start = Some(Pose {
        x: 5.0,
        y: 0.0,
        heading: 0.0,
    });
    let layout = build_layout(&spec).unwrap();
    let first = layout.samples[0].pose;
    assert!(first.x.abs() < 1e-9 && (first.y - 5.0).abs() < 1e-9);
    assert!((first.heading - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
}

#[test]
fn centreline_errors_are_described() {
    let e = LayoutError::Centreline(CentrelineError::Empty);
    assert!(!e.to_string().is_empty());
}
