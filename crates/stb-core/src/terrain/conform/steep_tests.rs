//! Regression tests for ground beside steep roads (T-110).
use super::*;
use crate::surface::CrossProfile;
use crate::terrain::GridSpec;

/// A road along X at z = 0, 10 m wide, climbing `grade` m per metre, sampled
/// every `step` m from x = -50 to 50.
fn steep_road(grade: f64, step: f64) -> Vec<RoadSample> {
    let count = (100.0 / step) as usize;
    (0..=count)
        .map(|i| {
            let x = -50.0 + i as f64 * step;
            RoadSample {
                position: Vec3::new(x, (x + 50.0) * grade, 0.0),
                half_width_m: 5.0,
                cross_slope: 0.0,
                profile: CrossProfile::FLAT,
                shape: None,
            }
        })
        .collect()
}

/// How far the ground just past the road edge may stray from the road's height, metres.
/// Past the edge every nearby segment pulls the ground (so it stays continuous between
/// roads), and on a 45% grade with 5 m samples the neighbouring segment's closest point
/// is a little off in height (under 5 cm here); on the road itself the height is exact.
const SHOULDER_TOLERANCE_M: f64 = 0.05;

#[test]
fn neighbouring_segments_of_a_steep_road_do_not_pull_the_ground_down() {
    // T-110: a node covered by two neighbouring segments used to take the lower one's
    // height, leaving the ground up to a metre under a 45% road at its edge.
    let grid = GridSpec {
        origin_x: -60.0,
        origin_z: -24.0,
        spacing_m: 4.0,
        cols: 31,
        rows: 13,
    };
    let mut hf = Heightfield::flat(grid, 0.0).unwrap();
    let grade = 0.45;
    let spec = ConformSpec {
        shoulder_m: 6.0,
        blend_m: 20.0,
        max_blend_m: 0.0,
        max_slope: 0.0,
        // On: a straight road has nothing on its other side, so it must change nothing.
        gap_fill_m: crate::terrain::DEFAULT_GAP_FILL_M,
        sink_m: 0.0,
    };
    conform_to_road(&mut hf, &steep_road(grade, 5.0), &spec);
    // Along the road's edge and a metre past it, the ground meets the road's height.
    // (Stopping short of the road's ends, where the grid clamps to the last sample.)
    for k in 0..90 {
        let x = -45.0 + f64::from(k);
        for z in [0.0, 3.0, 5.0, 6.0] {
            let want = (x + 50.0) * grade;
            let tolerance = if z <= 4.0 { 0.02 } else { SHOULDER_TOLERANCE_M };
            assert!(
                (hf.sample(x, z) - want).abs() < tolerance,
                "at {x},{z}: {}",
                hf.sample(x, z) - want
            );
        }
    }
}

#[test]
fn a_closed_loops_last_and_first_segments_are_neighbours() {
    // The wrap-around joint of a loop counts as one road, an open road's ends do not.
    let ring = |closed| Ring {
        segments: 6,
        closed,
    };
    assert!(ring(true).neighbours(0, 5) && !ring(false).neighbours(0, 5));
    assert!(ring(false).neighbours(2, 3) && ring(false).neighbours(4, 4));
    assert!(!ring(true).neighbours(0, 3));
}
