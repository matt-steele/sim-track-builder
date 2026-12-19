//! Unit tests for layout guards and the seam fade.

use super::*;
use crate::layout::build::build_layout;
use crate::layout::spec::{ApexType, CornerSpec, Pose, StraightSpec, TurnDirection};

/// A straight of the given width and length.
fn straight(width_m: f64, length_m: Option<f64>) -> ElementSpec {
    ElementSpec::Straight(StraightSpec { width_m, length_m })
}

/// A layout of the given elements.
fn spec(elements: Vec<ElementSpec>) -> TrackSpec {
    TrackSpec {
        elements,
        ..TrackSpec::default()
    }
}

#[test]
fn refuses_files_that_would_exhaust_memory() {
    assert_eq!(
        validate(&spec(vec![])),
        Err(LayoutError::BadElementCount(0))
    );
    assert_eq!(
        validate(&spec(vec![straight(10.0, Some(1e7))])),
        Err(LayoutError::TooLong(1e7))
    );
    // A width past the editor's range is refused before anything is sized from it (it once
    // aborted the app with a multi-terabyte allocation).
    for width in [1e308, 1e9, MAX_WIDTH_M + 0.5, MIN_WIDTH_M - 0.5] {
        assert_eq!(
            validate(&spec(vec![straight(width, None)])),
            Err(LayoutError::BadNumber(0))
        );
    }
    for width in [MIN_WIDTH_M, MAX_WIDTH_M] {
        assert_eq!(validate(&spec(vec![straight(width, None)])), Ok(()));
    }
    assert_eq!(
        validate(&spec(vec![straight(10.0, None), straight(f64::NAN, None)])),
        Err(LayoutError::BadNumber(1))
    );
    assert_eq!(
        validate(&spec(vec![straight(-1.0, None)])),
        Err(LayoutError::BadNumber(0))
    );
    let bad_corner = ElementSpec::Corner(CornerSpec {
        width_m: 10.0,
        direction: TurnDirection::Left,
        tightness: 0.5,
        turn_deg: f64::INFINITY,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    });
    assert_eq!(
        validate(&spec(vec![bad_corner])),
        Err(LayoutError::BadNumber(0))
    );
    assert_eq!(validate(&spec(vec![straight(10.0, None)])), Ok(()));
    for e in [
        LayoutError::BadNumber(0),
        LayoutError::TooLong(1.0),
        LayoutError::BadPlacement,
    ] {
        assert!(!e.to_string().is_empty());
    }
}

#[test]
fn refuses_unusable_shape_sliders_and_placement() {
    let corner = |radius_change| {
        ElementSpec::Corner(CornerSpec {
            width_m: 10.0,
            direction: TurnDirection::Left,
            tightness: 0.5,
            turn_deg: 90.0,
            radius_change,
            width_change: 0.0,
            apex_type: ApexType::Single,
        })
    };
    assert_eq!(
        validate(&spec(vec![corner(f64::NAN)])),
        Err(LayoutError::BadNumber(0))
    );
    let mut placed = spec(vec![corner(0.0)]);
    placed.rotation_rad = Some(f64::NAN);
    assert_eq!(validate(&placed), Err(LayoutError::BadPlacement));
    placed.rotation_rad = None;
    placed.start = Some(Pose {
        x: f64::INFINITY,
        ..Pose::default()
    });
    assert_eq!(validate(&placed), Err(LayoutError::BadPlacement));
}

/// A sample at `s` with half width `w`.
fn sample(s: f64, w: f64) -> LayoutSample {
    LayoutSample {
        s,
        pose: Pose::default(),
        curvature: 0.0,
        half_width: w,
        trim_left: 0.0,
        trim_right: 0.0,
        element: 0,
    }
}

#[test]
fn the_seam_fades_from_the_end_width() {
    let mut samples: Vec<_> = (0..=40).map(|i| sample(f64::from(i), 4.0)).collect();
    samples[40].half_width = 7.0;
    fade_seam(&mut samples);
    assert!((samples[0].half_width - 7.0).abs() < 1e-12);
    assert!((samples[20].half_width - 4.0).abs() < 1e-12);
    assert!((samples[40].half_width - 7.0).abs() < 1e-12);
    // Already continuous: unchanged.
    let mut flat: Vec<_> = (0..=4).map(|i| sample(f64::from(i), 4.0)).collect();
    fade_seam(&mut flat);
    assert!(flat.iter().all(|p| p.half_width == 4.0));
}

#[test]
fn closed_layouts_have_no_width_notch() {
    // A square that starts with a corner and ends with a wider straight. The
    // corners share one width, so they share one radius and the loop closes;
    // a straight's width does not move its ends.
    let mut elements = Vec::new();
    for width in [8.0, 8.0, 8.0, 14.0] {
        elements.push(ElementSpec::Corner(CornerSpec {
            width_m: 8.0,
            direction: TurnDirection::Right,
            tightness: 0.5,
            turn_deg: 90.0,
            radius_change: 0.0,
            width_change: 0.0,
            apex_type: ApexType::Single,
        }));
        elements.push(straight(width, Some(100.0)));
    }
    let layout = build_layout(&TrackSpec {
        elements,
        closed: true,
        ..TrackSpec::default()
    })
    .unwrap();
    assert!(layout.closed);
    let steps = layout
        .samples
        .windows(2)
        .map(|w| (w[1].half_width - w[0].half_width).abs());
    assert!(steps.fold(0.0, f64::max) < 0.5);
}
