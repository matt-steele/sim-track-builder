//! Unit tests for fitting a pit lane sample to the ground.

use super::*;
use crate::pit::export::lane::test_ground::{CrownedRoad, east, north_slope};

#[test]
fn edges_lie_to_the_frames_side_in_plan() {
    // Heading east, the side is north.
    let (x, y) = plan_edge(&east(3.0, 4.0, 2.0, 2.0), 2.0);
    assert!((x - 3.0).abs() < 1e-12 && (y - 6.0).abs() < 1e-12);
}

#[test]
fn columns_run_from_the_left_edge_to_the_right() {
    assert!((column_lateral(0, 4.0, 2.0) - 4.0).abs() < 1e-12);
    assert!(column_lateral(PROFILE_COLUMNS / 2, 4.0, 2.0).abs() < 1e-12);
    assert!((column_lateral(PROFILE_COLUMNS - 1, 4.0, 2.0) + 2.0).abs() < 1e-12);
}

#[test]
fn a_plane_fits_as_a_banking_with_no_shape() {
    // 4 m left (north) and 2 m right of y = 10: ground 1.4 and 0.8 at the edges.
    let fitted = fit(&east(0.0, 10.0, 4.0, 2.0), &north_slope);
    assert!((fitted.slope - 0.1).abs() < 1e-12);
    assert!((fitted.height - 1.0).abs() < 1e-12);
    assert!(fitted.shape.columns().iter().all(|h| h.abs() < 1e-12));
    assert_eq!(fitted.clearance_m, f64::INFINITY);
}

#[test]
fn a_crown_fits_as_a_shape_above_the_line_between_the_edges() {
    let road = CrownedRoad {
        crest: 0.0,
        reach: 1.0,
    };
    let fitted = fit(&east(0.0, 0.0, 3.0, 3.0), &road);
    // The edges are 0.09 m below the crest, the line between them is level.
    assert!(fitted.slope.abs() < 1e-12);
    assert!((fitted.height - 0.21).abs() < 1e-12);
    let columns = fitted.shape.columns();
    assert!(columns[0].abs() < 1e-12 && columns[PROFILE_COLUMNS - 1].abs() < 1e-12);
    assert!((columns[PROFILE_COLUMNS / 2] - 0.09 / 3.0).abs() < 1e-12);
    // Only the middle metre either side is road, which is enough to touch it.
    assert_eq!(fitted.clearance_m, 0.0);
}

#[test]
fn a_lane_with_no_width_sits_level_on_its_centre() {
    let fitted = fit(&east(0.0, 10.0, 0.0, 0.0), &north_slope);
    assert_eq!(fitted.slope, 0.0);
    assert!((fitted.height - 1.0).abs() < 1e-12);
    assert!(fitted.shape.is_flat());
    // Its clearance is its centre's.
    let road = CrownedRoad {
        crest: 0.0,
        reach: 1.0,
    };
    assert!((fit(&east(0.0, 10.0, 0.0, 0.0), &road).clearance_m - 9.0).abs() < 1e-12);
}
