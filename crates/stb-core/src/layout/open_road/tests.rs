//! Unit tests for the parent module.
use crate::layout::spec::{
    ApexType, CornerSpec, ElementSpec, StraightSpec, TrackSpec, TurnDirection,
};
use crate::layout::{EXPORT_STEP_M, build_layout};

/// A straight of `length_m` metres then a left 90° corner, open.
fn sprint(length_m: f64) -> TrackSpec {
    TrackSpec {
        elements: vec![
            ElementSpec::Straight(StraightSpec {
                width_m: 10.0,
                length_m: Some(length_m),
            }),
            ElementSpec::Corner(CornerSpec {
                width_m: 10.0,
                direction: TurnDirection::Left,
                tightness: 0.5,
                turn_deg: 90.0,
                radius_change: 0.0,
                width_change: 0.0,
                apex_type: ApexType::Single,
            }),
        ],
        ..TrackSpec::default()
    }
}

#[test]
fn open_centreline_runs_from_the_start_to_the_end() {
    // Two lengths, so the end falls on a stride and between strides.
    for length in [100.0, 100.3] {
        let layout = build_layout(&sprint(length)).unwrap();
        let road = layout.open_centreline().unwrap();
        assert!(road.is_open());
        let frames = road.frames();
        // It starts at the layout's start and ends exactly at its end.
        let first = layout.samples[0].frame();
        let last = layout.samples[layout.samples.len() - 1].frame();
        assert_eq!(frames[0].position, first.position);
        assert_eq!(frames[frames.len() - 1].position, last.position);
        assert!((road.length() - layout.length_m).abs() < 1e-9);
        // Steps are at most the export spacing.
        assert!(
            frames
                .windows(2)
                .all(|w| w[1].distance - w[0].distance <= EXPORT_STEP_M + 1e-9)
        );
    }
}
