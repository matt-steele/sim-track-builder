//! Unit tests for preparing a layout for export.

use super::*;
use crate::export::{build_track_files, verify};
use crate::layout::{ApexType, CornerSpec, ElementSpec, StraightSpec, TrackSpec, TurnDirection};
use crate::track::CentrelineSource;

/// A closed circuit starting on a short straight, with hairpins.
fn circuit(long: f64) -> Centreline {
    let mut elements = Vec::new();
    for side in [40.0, long, 40.0, long] {
        elements.push(ElementSpec::Straight(StraightSpec {
            width_m: 8.0,
            length_m: Some(side),
        }));
        elements.push(ElementSpec::Corner(CornerSpec {
            width_m: 8.0,
            direction: TurnDirection::Left,
            tightness: 1.0,
            turn_deg: 90.0,
            radius_change: 0.0,
            width_change: 0.0,
            apex_type: ApexType::Single,
        }));
    }
    TrackSpec {
        elements,
        closed: true,
        ..TrackSpec::default()
    }
    .centreline()
    .unwrap()
}

/// Settings with small textures.
fn spec() -> ExportSpec {
    ExportSpec {
        texture_side: 16,
        ..ExportSpec::new("layout")
    }
}

#[test]
fn a_user_layout_exports_once_prepared() {
    // Unprepared, the grid lands on the short straight; prepared, the whole folder verifies.
    let line = circuit(250.0);
    assert!(build_track_files(&line, &spec()).is_err());
    let (placed, fitted) = prepare_line(&line, &spec()).unwrap();
    assert!(fitted.scene.grass_width_m < spec().scene.grass_width_m);
    verify(&build_track_files(&placed, &fitted).unwrap()).unwrap();
}

#[test]
fn layouts_with_no_long_straight_report_why() {
    assert!(matches!(
        prepare_line(&circuit(60.0), &spec()),
        Err(ExportError::Scene(_))
    ));
}
