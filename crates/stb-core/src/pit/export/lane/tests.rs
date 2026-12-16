//! Unit tests for the pit lane's road surface.

use super::fit::plan_edge;
use super::test_ground::{CrownedRoad, east, north_slope};
use super::*;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};
use crate::pit::{PitLaneSpec, Side, build_pit};
use crate::surface::ProfilePreset;

/// The default pit lane beside the stadium's first straight, laid on `ground`.
fn lane_on(ground: Ground, profile: CrossProfile) -> Centreline {
    let spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left);
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    lane_line(&shape, ground, profile).unwrap()
}

/// How far `frame`'s surface `lateral` metres from its centre stands above the ground
/// plus [`PIT_LIFT_M`].
fn above_ground(frame: &Frame, ground: Ground, lateral: f64) -> f64 {
    let (x, y) = plan_edge(frame, lateral);
    frame.point_at(lateral).y - ground.height(x, y) - PIT_LIFT_M
}

/// A fit with only its clearance from the road set.
fn fit_clear_by(clearance_m: f64) -> Fit {
    Fit {
        height: 0.0,
        slope: 0.0,
        shape: CrossProfile::FLAT,
        clearance_m,
    }
}

#[test]
fn a_crowned_banked_frame_rests_its_lower_edge_on_the_banking() {
    let frame = east(0.0, 0.0, 3.0, 3.0)
        .with_cross_slope(0.1)
        .with_profile(ProfilePreset::Crowned.cross_profile());
    let raised = raised_to_edges(frame);
    // The edges against the banked line through where the centre was.
    let below =
        |lateral: f64| frame.position.y + frame.cross_slope * lateral - raised.point_at(lateral).y;
    // A crown falls equally to both edges, so both end on the banked line.
    assert!(below(3.0).abs() < 1e-9 && below(-3.0).abs() < 1e-9);
    assert!(raised.position.y > 0.0);
}

#[test]
fn the_profile_grows_with_clearance_from_the_road() {
    let half = PROFILE_CLEARANCE_M / 2.0;
    assert_eq!(profile_share(&fit_clear_by(0.0)), 0.0);
    assert!((profile_share(&fit_clear_by(half)) - 0.5).abs() < 1e-12);
    assert_eq!(profile_share(&fit_clear_by(PROFILE_CLEARANCE_M * 4.0)), 1.0);
    // A lane on ground with no road carries all of its profile.
    assert_eq!(profile_share(&fit_clear_by(f64::INFINITY)), 1.0);
}

#[test]
fn the_section_is_the_grounds_shape_plus_a_share_of_the_lanes() {
    let mut fitted = fit_clear_by(f64::INFINITY);
    fitted.shape = CrossProfile::from_columns([0.01; crate::surface::PROFILE_COLUMNS]);
    let own = ProfilePreset::Crowned.cross_profile();
    let section = surface_profile(&fitted, &own, 0.5);
    let expected = |j: usize| 0.01 + own.columns()[j] * 0.5;
    assert!(
        section
            .columns()
            .iter()
            .enumerate()
            .all(|(j, h)| (h - expected(j)).abs() < 1e-12)
    );
}

#[test]
fn a_lane_across_a_slope_banks_with_it() {
    let lane = lane_on(&north_slope, CrossProfile::FLAT);
    assert!(lane.frames().iter().all(|f| {
        [f.half_width_left, -f.half_width_right]
            .into_iter()
            .all(|lateral| above_ground(f, &north_slope, lateral).abs() < 1e-9)
    }));
    let mid = lane.frames()[lane.len() / 2];
    assert!((mid.cross_slope - 0.1).abs() < 1e-6);
    assert!((lane.length() - lane.frames().last().unwrap().distance - PIT_STEP_M).abs() < 1e-9);
}

#[test]
fn a_crowned_lane_on_the_main_road_takes_the_roads_shape() {
    // The whole lane lies on a crowned road; its own crown would stand above the road.
    let mid_y = lane_on(&north_slope, CrossProfile::FLAT).frames()[0]
        .position
        .z;
    let road = CrownedRoad {
        crest: -mid_y,
        reach: 1000.0,
    };
    let lane = lane_on(&road, ProfilePreset::Crowned.cross_profile());
    // Every column sits the lane's lift above the road: no step where they meet.
    let columns = crate::surface::PROFILE_COLUMNS;
    assert!(lane.frames().iter().all(|f| {
        (0..columns).all(|j| {
            let u = crate::surface::column_u(j);
            let lateral = if u <= 0.0 {
                -u * f.half_width_left
            } else {
                -u * f.half_width_right
            };
            above_ground(f, &road, lateral).abs() < 1e-9
        })
    }));
}
