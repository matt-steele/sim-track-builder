//! Tests for the widened, multi-road blend beside roads far above the ground (T-127).
use super::*;
use crate::surface::CrossProfile;
use crate::terrain::GridSpec;
use crate::terrain::MAX_BLEND_LIMIT_M;
use crate::terrain::overpass::OVERPASS_CLEARANCE_M;

/// A 76 x 76 grid at 4 m spacing from (-150, -150), all at 0 m.
fn field() -> Heightfield {
    let spec = GridSpec {
        origin_x: -150.0,
        origin_z: -150.0,
        spacing_m: 4.0,
        cols: 76,
        rows: 76,
    };
    Heightfield::flat(spec, 0.0).unwrap()
}

/// A level road, 10 m wide, from `from` to `to` through the middle, at height `y`.
fn level_road(from: Vec3, to: Vec3, y: f64) -> Vec<RoadSample> {
    let at = |p: Vec3, t: f64| Vec3::new(p.x + (to.x - from.x) * t, y, p.z + (to.z - from.z) * t);
    [0.0, 0.5, 1.0]
        .into_iter()
        .map(|t| RoadSample {
            position: at(from, t),
            half_width_m: 5.0,
            cross_slope: 0.0,
            profile: CrossProfile::FLAT,
            shape: None,
        })
        .collect()
}

/// A road along X at z = `z` and height `y`.
fn along_x(z: f64, y: f64) -> Vec<RoadSample> {
    level_road(Vec3::new(-140.0, y, z), Vec3::new(140.0, y, z), y)
}

/// The ground heights at x = 0 for z from `z0` to `z1`, one per grid row (4 m).
fn column(hf: &Heightfield, z0: i32, z1: i32) -> Vec<f64> {
    (z0..=z1)
        .step_by(4)
        .map(|z| hf.sample(0.0, f64::from(z)))
        .collect()
}

/// The ground's steepest grade between neighbouring samples `step` metres apart.
fn steepest(heights: &[f64], step: f64) -> f64 {
    heights
        .windows(2)
        .map(|w| (w[1] - w[0]).abs() / step)
        .fold(0.0, f64::max)
}

#[test]
fn a_tall_road_gets_a_gentle_long_embankment() {
    // A road 30 m up on flat ground: still at its height in the shoulder, still well
    // up 40 m out (a 20 m blend would be flat by 22 m), and never steeper than ~0.7.
    let mut hf = field();
    conform_to_road(&mut hf, &along_x(0.0, 30.0), &ConformSpec::default());
    let ground = column(&hf, 8, 120);
    assert!((ground[0] - 29.95).abs() < 0.1, "{}", ground[0]);
    assert!(hf.sample(0.0, 45.0) > 5.0);
    assert!(steepest(&ground, 4.0) < 0.7, "{}", steepest(&ground, 4.0));
    // The old fixed blend would be a cliff by comparison.
    let mut narrow = field();
    let fixed = ConformSpec {
        max_blend_m: 0.0,
        max_slope: 0.0,
        ..ConformSpec::default()
    };
    conform_to_road(&mut narrow, &along_x(0.0, 30.0), &fixed);
    assert!(steepest(&column(&narrow, 8, 120), 4.0) > 1.0);
}

#[test]
fn ground_between_two_roads_at_different_heights_has_no_step() {
    // Roads 100 m apart, 5 m and 25 m up: the ground between them rises steadily.
    let mut hf = field();
    let mut roads = along_x(-50.0, 5.0);
    // A separate polyline: leave a gap so the two are not one road (a repeat of the
    // first sample would close a loop).
    roads.extend(along_x(50.0, 25.0));
    conform_to_road(&mut hf, &roads[..3], &ConformSpec::default());
    let mut both = field();
    conform_to_road(&mut both, &roads, &ConformSpec::default());
    let ground = column(&both, -44, 44);
    assert!(steepest(&ground, 4.0) < 1.0, "{}", steepest(&ground, 4.0));
    assert!(ground.first().unwrap() < ground.last().unwrap());
}

#[test]
fn ground_round_an_overpass_follows_the_lower_road() {
    // A level road along X at 0 m crossed by a deck along Z at 8 m, sampled every 4 m
    // (T-129). Round the crossing the ground follows the lower road, under the deck it
    // stays clear of it, and far along the deck its approach is on an embankment again.
    let mut hf = field();
    let mut roads = along_x(0.0, 0.0);
    roads.extend((-35..=35).map(|k| RoadSample {
        position: Vec3::new(0.0, 8.0, f64::from(k) * 4.0),
        half_width_m: 5.0,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
        shape: None,
    }));
    conform_to_road(&mut hf, &roads, &ConformSpec::default());
    // Beside the crossing and under the deck off the lower road: the lower road's height.
    assert!(hf.sample(12.0, 8.0).abs() < 0.1, "{}", hf.sample(12.0, 8.0));
    assert!(hf.sample(0.0, 8.0).abs() < 0.1, "{}", hf.sample(0.0, 8.0));
    // Under the deck, clear of it or meeting it; on its approach, just under it.
    assert_clear_or_meeting(&hf, |_| 8.0);
    assert!((hf.sample(0.0, 100.0) - 8.0).abs() < 0.1);
}

/// Asserts that along x = -2 (node column 37 of [`field`]), between the deck's ends
/// at z = ±140, the ground is everywhere
/// either just under the road at `road_m(z)` or at least the clearance below it: never
/// a pit a little under the road (T-129).
fn assert_clear_or_meeting(hf: &Heightfield, road_m: impl Fn(f64) -> f64) {
    for row in 2..74 {
        let z = -150.0 + 4.0 * f64::from(row);
        let (road, ground) = (road_m(z), hf.height(37, row as usize));
        let meets = (road - ground - ConformSpec::default().sink_m).abs() < 0.1;
        let clear = road - ground >= OVERPASS_CLEARANCE_M - 1e-4;
        assert!(meets || clear, "at z {z}: road {road}, ground {ground}");
    }
}

#[test]
fn a_sloping_deck_over_sloping_ground_has_no_pit_at_its_ends() {
    // A deck along Z climbing 2 m to 14 m, over a road along X at 0 m, on ground
    // sloping up 3% to the north: the ground meets the deck right up to each bridge
    // end and is either well clear under it or meets it.
    let slope = |z: f64| 0.03 * z;
    let mut hf = field();
    for row in 0..76 {
        for col in 0..76 {
            hf.set_height(col, row, slope(-150.0 + 4.0 * row as f64));
        }
    }
    let deck = |z: f64| 8.0 + z * 6.0 / 140.0;
    let mut roads = along_x(0.0, 0.0);
    roads.extend((-35..=35).map(|k| {
        let z = f64::from(k) * 4.0;
        RoadSample {
            position: Vec3::new(0.0, deck(z), z),
            half_width_m: 5.0,
            cross_slope: 0.0,
            profile: CrossProfile::FLAT,
            shape: None,
        }
    }));
    conform_to_road(&mut hf, &roads, &ConformSpec::default());
    assert_clear_or_meeting(&hf, deck);
    // Under the crossing the ground follows the lower road.
    assert!(hf.sample(0.0, 8.0).abs() < 0.3, "{}", hf.sample(0.0, 8.0));
}

#[test]
fn only_nodes_within_a_segments_reach_are_covered() {
    // With no gap fill, a road level with the ground reaches 22 m past its edge; one 30 m
    // up reaches 102 m.
    let covered = |y: f64| {
        // Natural ground 1 m below the lowest road, so any cover moves it.
        let mut hf = Heightfield::flat(*field().spec(), -1.0).unwrap();
        let spec = ConformSpec {
            gap_fill_m: 0.0,
            ..ConformSpec::default()
        };
        conform_to_road(&mut hf, &along_x(0.0, y), &spec);
        // The node at x = 0 and z = 60 (60 - 5 = 55 m past the edge).
        (hf.height(150 / 4, (60 + 150) / 4) + 1.0).abs() > 1e-6
    };
    assert!(!covered(0.0));
    assert!(covered(30.0));
}

#[test]
fn a_segments_reach_grows_with_height_and_banking() {
    // Gap fill off: its reach would hide the blend's.
    let blend = ConformSpec {
        gap_fill_m: 0.0,
        ..ConformSpec::default()
    }
    .blend();
    let sample = |y: f64, cross_slope: f64| RoadSample {
        position: Vec3::new(0.0, y, 0.0),
        half_width_m: 5.0,
        cross_slope,
        profile: CrossProfile::FLAT,
        shape: None,
    };
    let flat = segment_reach_m(&blend, &sample(0.0, 0.0), &sample(0.0, 0.0), (0.0, 0.0));
    let tall = segment_reach_m(&blend, &sample(30.0, 0.0), &sample(30.0, 0.0), (0.0, 0.0));
    let banked = segment_reach_m(&blend, &sample(8.0, 0.2), &sample(8.0, 0.2), (0.0, 0.0));
    let level = segment_reach_m(&blend, &sample(8.0, 0.0), &sample(8.0, 0.0), (0.0, 0.0));
    assert_eq!(flat, blend.shoulder_m + blend.blend_m);
    assert!(tall > flat && banked >= level);
    // The gap fill does not widen a segment's own reach: it sees the road's chords.
    let filled = ConformSpec::default().blend();
    let reach = segment_reach_m(&filled, &sample(0.0, 0.0), &sample(0.0, 0.0), (0.0, 0.0));
    assert_eq!(reach, filled.shoulder_m + filled.blend_m);
}

#[test]
fn the_conform_spec_converts_to_a_capped_blend() {
    let spec = ConformSpec {
        max_blend_m: 1e9,
        ..ConformSpec::default()
    };
    let blend = spec.blend();
    assert_eq!(blend.max_blend_m, MAX_BLEND_LIMIT_M);
    assert_eq!(
        (blend.shoulder_m, blend.blend_m, blend.max_slope),
        (spec.shoulder_m, spec.blend_m, spec.max_slope)
    );
}
