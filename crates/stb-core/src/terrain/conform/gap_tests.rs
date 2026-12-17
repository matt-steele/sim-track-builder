//! Tests for the preview's node-by-node path with the gap fill on: the ground between
//! two nearby stretches of one road is graded across, and stays continuous where the
//! grading fades out as the stretches part.
use super::*;
use crate::surface::CrossProfile;
use crate::terrain::GridSpec;

/// Road height above the flat natural ground, metres.
const ROAD_M: f64 = 6.0;
/// Half the road's width, metres.
const HALF_WIDTH_M: f64 = 4.0;

/// A 201 x 161 grid at 1 m spacing from (-100, -80), all at 0 m.
fn field() -> Heightfield {
    let spec = GridSpec {
        origin_x: -100.0,
        origin_z: -80.0,
        spacing_m: 1.0,
        cols: 201,
        rows: 161,
    };
    Heightfield::flat(spec, 0.0).unwrap()
}

/// A flat road sample at plan (`x`, `z`), [`ROAD_M`] up.
fn sample(x: f64, z: f64) -> RoadSample {
    RoadSample {
        position: Vec3::new(x, ROAD_M, z),
        half_width_m: HALF_WIDTH_M,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
        shape: None,
    }
}

/// The polyline through plan `points`, a sample every metre or so along each leg.
fn polyline(points: &[(f64, f64)]) -> Vec<RoadSample> {
    let mut samples = vec![sample(points[0].0, points[0].1)];
    for pair in points.windows(2) {
        let ((x0, z0), (x1, z1)) = (pair[0], pair[1]);
        let steps = (x1 - x0).hypot(z1 - z0).ceil().max(1.0);
        for i in 1..=steps as usize {
            let t = i as f64 / steps;
            samples.push(sample(x0 + (x1 - x0) * t, z0 + (z1 - z0) * t));
        }
    }
    samples
}

/// A hairpin: two legs along X, centres 40 m apart (32 m between edges), joined at x = 60.
fn hairpin() -> Vec<RoadSample> {
    polyline(&[(-90.0, -20.0), (60.0, -20.0), (60.0, 20.0), (-90.0, 20.0)])
}

/// The default spec with no sink and the gap fill at `gap_fill_m`.
fn spec(gap_fill_m: f64) -> ConformSpec {
    ConformSpec {
        gap_fill_m,
        sink_m: 0.0,
        ..ConformSpec::default()
    }
}

/// Height of `hf` at world node (`x`, `z`).
fn at(hf: &Heightfield, x: f64, z: f64) -> f64 {
    hf.height((x + 100.0) as usize, (z + 80.0) as usize)
}

#[test]
fn a_hairpin_gap_is_graded_across_with_the_fill_on() {
    // Midway between the legs: at road height with the fill, well down without it.
    let mut filled = field();
    conform_to_road(&mut filled, &hairpin(), &spec(DEFAULT_GAP_FILL_M));
    let mut open = field();
    conform_to_road(&mut open, &hairpin(), &spec(0.0));
    assert!(
        (at(&filled, 0.0, 0.0) - ROAD_M).abs() < 0.1,
        "{}",
        at(&filled, 0.0, 0.0)
    );
    assert!(
        at(&open, 0.0, 0.0) < ROAD_M - 1.0,
        "{}",
        at(&open, 0.0, 0.0)
    );
}

#[test]
fn the_height_is_continuous_where_the_grading_fades_out() {
    // A V opening west from x = 80: along its bisector the gap grows from nothing past
    // the fill width and its fade, so the grading ends somewhere on the way. No step
    // between neighbouring nodes is steeper than the embankment limit allows.
    let road = polyline(&[(-100.0, -70.0), (80.0, 0.0), (-100.0, 70.0)]);
    let mut hf = field();
    conform_to_road(&mut hf, &road, &spec(DEFAULT_GAP_FILL_M));
    let heights: Vec<f64> = (-99..=70).map(|x| at(&hf, f64::from(x), 0.0)).collect();
    let steepest = heights
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f64::max);
    assert!(steepest < 1.0, "steepest step {steepest} m per metre");
    // The grading did end: the far, wide end has dropped well below the road.
    assert!(heights[0] < ROAD_M - 1.0, "{}", heights[0]);
}
