//! Unit tests for fitting the ground to several roads at once (T-182).
use super::*;
use crate::surface::CrossProfile;
use crate::terrain::{DEFAULT_GAP_FILL_M, GridSpec};

/// Road height above the flat natural ground, metres.
const ROAD_M: f64 = 6.0;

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

/// A flat sample at plan (`x`, `z`), `half_width_m` wide each side, [`ROAD_M`] up.
fn sample(x: f64, z: f64, half_width_m: f64) -> RoadSample {
    RoadSample {
        position: Vec3::new(x, ROAD_M, z),
        half_width_m,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
        shape: None,
    }
}

/// A straight chain along X at `z` from x = -60 to 60, sampled every 4 m.
fn leg(z: f64, half_width_m: f64) -> Vec<RoadSample> {
    (-15..=15)
        .map(|i| sample(f64::from(i) * 4.0, z, half_width_m))
        .collect()
}

/// The default fit with no sink, so heights read as the roads'.
fn spec() -> ConformSpec {
    ConformSpec {
        gap_fill_m: DEFAULT_GAP_FILL_M,
        sink_m: 0.0,
        ..ConformSpec::default()
    }
}

/// Height of `hf` at world node (`x`, `z`).
fn at(hf: &Heightfield, x: f64, z: f64) -> f64 {
    hf.height((x + 100.0) as usize, (z + 80.0) as usize)
}

#[test]
fn a_second_road_grades_the_gap_the_first_leaves() {
    // Two legs 40 m apart: between them the ground falls away with one road alone and
    // is graded across with both.
    let (main, other) = (leg(-20.0, 4.0), leg(20.0, 4.0));
    let mut alone = field();
    conform_to_roads(&mut alone, &[&main], &spec());
    let mut both = field();
    conform_to_roads(&mut both, &[&main, &other], &spec());
    assert!(
        at(&alone, 0.0, 14.0) < ROAD_M - 1.0,
        "{}",
        at(&alone, 0.0, 14.0)
    );
    assert!(
        (at(&both, 0.0, 0.0) - ROAD_M).abs() < 0.2,
        "{}",
        at(&both, 0.0, 0.0)
    );
}

#[test]
fn one_road_matches_conform_to_road() {
    // The single-road entry point is the several-road one with one chain.
    let main = leg(0.0, 4.0);
    let (mut one, mut many) = (field(), field());
    conform_to_road(&mut one, &main, &spec());
    conform_to_roads(&mut many, &[&main], &spec());
    assert_eq!(one, many);
}

#[test]
fn an_empty_chain_is_ignored() {
    let main = leg(0.0, 4.0);
    let (mut with, mut without) = (field(), field());
    conform_to_roads(&mut with, &[&main, &[]], &spec());
    conform_to_roads(&mut without, &[&main], &spec());
    assert_eq!(with, without);
}

#[test]
fn a_zero_width_chain_is_a_seam_the_ground_meets() {
    // A seam line 6 m up: the ground on it is at its height, and rises towards it.
    let seam = leg(0.0, 0.0);
    let mut hf = field();
    conform_to_roads(&mut hf, &[&seam], &spec());
    assert!(
        (at(&hf, 0.0, 0.0) - ROAD_M).abs() < 1e-9,
        "{}",
        at(&hf, 0.0, 0.0)
    );
    assert!(at(&hf, 0.0, 1.0) > 0.0 && at(&hf, 0.0, 30.0).abs() < ROAD_M);
}
