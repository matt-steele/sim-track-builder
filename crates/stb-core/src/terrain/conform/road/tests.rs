//! Unit tests for the parent module.
use super::*;
use crate::surface::CrossProfile;
use crate::terrain::{DEFAULT_GAP_FILL_M, Heightfield};

/// Road height above the flat natural ground, metres.
const ROAD_M: f64 = 6.0;

/// A 201 x 161 grid at 1 m spacing from (-100, -80).
fn grid() -> GridSpec {
    GridSpec {
        origin_x: -100.0,
        origin_z: -80.0,
        spacing_m: 1.0,
        cols: 201,
        rows: 161,
    }
}

/// A flat road sample at plan (`x`, `z`), 8 m wide, [`ROAD_M`] up.
fn sample(x: f64, z: f64) -> RoadSample {
    RoadSample {
        position: Vec3::new(x, ROAD_M, z),
        half_width_m: 4.0,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
    }
}

/// A hairpin sampled every 2 m: west along z = -20 to x = 60, across, and back along z = 20.
fn hairpin() -> Vec<RoadSample> {
    let mut samples: Vec<RoadSample> = (-45..=30)
        .map(|i| sample(f64::from(i) * 2.0, -20.0))
        .collect();
    samples.extend((-9..=10).map(|i| sample(60.0, f64::from(i) * 2.0)));
    samples.extend((-45..30).rev().map(|i| sample(f64::from(i) * 2.0, 20.0)));
    samples
}

/// A 2 m shoulder, 20 m blend to a 0.6 grade, and the gap fill `gap_fill_m` wide.
fn blend(gap_fill_m: f64) -> BlendSpec {
    BlendSpec {
        shoulder_m: 2.0,
        blend_m: 20.0,
        max_blend_m: 100.0,
        max_slope: 0.6,
        gap_fill_m,
    }
}

/// What `road` does to the node at world (`x`, `z`) on [`grid`], natural ground at 0 m.
fn cover_at(road: &Road, spec: &BlendSpec, x: f64, z: f64) -> Cover {
    let node = ((x + 100.0) as usize, (z + 80.0) as usize);
    let hf = Heightfield::flat(grid(), 0.0).unwrap();
    road.cover(hf.node_position(node.0, node.1), node, 0.0, spec, 0.0)
}

#[test]
fn new_builds_chords_only_with_the_fill_on() {
    let samples = hairpin();
    let on = Road::new(&grid(), &samples, &blend(DEFAULT_GAP_FILL_M), (0.0, 0.0));
    assert!(on.chords.len() > 2 && on.chords.len() < samples.len() / 3);
    let off = Road::new(&grid(), &samples, &blend(0.0), (0.0, 0.0));
    assert!(off.chords.is_empty() && !off.ring.closed);
}

#[test]
fn reaches_says_whether_any_segment_or_chord_is_near() {
    // 50 m south of the south leg (46 m past its edge) only the fill's chords reach;
    // with the fill off nothing does. Midway between the legs both do.
    let samples = hairpin();
    let spec = blend(DEFAULT_GAP_FILL_M);
    let road = Road::new(&grid(), &samples, &spec, (0.0, 0.0));
    let off = Road::new(&grid(), &samples, &blend(0.0), (0.0, 0.0));
    assert!(road.reaches(100, 10) && !off.reaches(100, 10));
    assert!(road.reaches(100, 80) && off.reaches(100, 80));
}

#[test]
fn cover_finds_the_road_or_the_blend_or_nothing() {
    // On the south leg, 6 m past its edge, and far off in the north-west corner.
    let samples = hairpin();
    let spec = blend(DEFAULT_GAP_FILL_M);
    let road = Road::new(&grid(), &samples, &spec, (0.0, 0.0));
    let on = cover_at(&road, &spec, 0.0, -20.0).nearest.unwrap();
    assert!(on.beyond_edge_m <= 0.0 && (on.road_height_m - ROAD_M).abs() < 1e-9);
    let beside = cover_at(&road, &spec, 0.0, -30.0);
    assert!((beside.nearest.unwrap().beyond_edge_m - 6.0).abs() < 1e-9);
    assert!(beside.blend.height(&spec, 0.0) > 0.0);
    let far = cover_at(&road, &spec, -100.0, 80.0);
    assert!(far.nearest.is_none() && far.blend.height(&spec, 0.0).abs() < 1e-12);
}

#[test]
fn cover_grades_the_gap_from_the_chords() {
    // Midway between the legs the fill holds the ground at road height.
    let samples = hairpin();
    let spec = blend(DEFAULT_GAP_FILL_M);
    let road = Road::new(&grid(), &samples, &spec, (0.0, 0.0));
    let mid = cover_at(&road, &spec, 0.0, 0.0).blend.height(&spec, 0.0);
    assert!((mid - ROAD_M).abs() < 0.05, "{mid}");
}

#[test]
fn hit_measures_from_the_edge_and_sinks_the_height() {
    let found = segment_distance(&sample(0.0, 0.0), &sample(10.0, 0.0), 5.0, 10.0, 0);
    let seam = hit(&found, 0.25);
    assert!(
        (seam.distance_m - 6.0).abs() < 1e-12 && (seam.height_m - (ROAD_M - 0.25)).abs() < 1e-12
    );
    assert_eq!(
        (seam.toward, seam.length_m, seam.facing),
        ((0.0, -1.0), 10.0, 1.0)
    );
}

#[test]
fn chords_join_samples_up_to_the_chord_length() {
    // Samples every 2 m for 20 m: chords of 8 m, then the 4 m left.
    let line: Vec<RoadSample> = (0..=10).map(|i| sample(f64::from(i) * 2.0, 0.0)).collect();
    let xs: Vec<f64> = chords(&line, 8.0).iter().map(|s| s.position.x).collect();
    assert_eq!(xs, [0.0, 8.0, 16.0, 20.0]);
    // Samples further apart than a chord are each kept; one or none give themselves back.
    let sparse = [sample(0.0, 0.0), sample(20.0, 0.0), sample(40.0, 0.0)];
    assert_eq!(chords(&sparse, 8.0).len(), 3);
    assert_eq!(chords(&sparse[..1], 8.0).len(), 1);
    assert!(chords(&[], 8.0).is_empty());
}

#[test]
fn ring_of_tells_a_loop_from_an_open_road() {
    // A repeated first sample closes the loop; two samples never do.
    let open = Ring::of(&hairpin());
    assert!(!open.closed && open.segments == hairpin().len() - 1);
    let mut lap = hairpin();
    lap.push(lap[0]);
    assert!(Ring::of(&lap).closed);
    let pair = [sample(0.0, 0.0), sample(0.0, 0.0)];
    assert!(!Ring::of(&pair).closed && Ring::of(&pair).segments == 1);
    assert_eq!(Ring::of(&[]).segments, 0);
}
