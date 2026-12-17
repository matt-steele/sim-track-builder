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
        shape: None,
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

/// A road along X at 0 m from x = -80 to 80, then back along Z over it at 8 m from
/// z = 60 to -60, closed into a loop; samples every 2 m (T-129).
fn bridged() -> Vec<RoadSample> {
    let at = |x: f64, y: f64, z: f64| RoadSample {
        position: Vec3::new(x, y, z),
        shape: None,
        ..sample(x, z)
    };
    let mut samples: Vec<RoadSample> = (-40..=40)
        .map(|i| at(f64::from(i) * 2.0, 0.0, 0.0))
        .collect();
    samples.extend((-30..=30).map(|i| at(0.0, 8.0, -f64::from(i) * 2.0)));
    samples.push(samples[0]);
    samples
}

#[test]
fn a_deck_shapes_no_ground_and_is_found_over_its_nodes() {
    let samples = bridged();
    let road = Road::new(&grid(), &samples, &blend(DEFAULT_GAP_FILL_M), (0.0, 0.0));
    // Node (0, 10): under the deck, off the lower road. The deck is over it.
    let (col, row) = (100, 90);
    let p = Vec3::new(0.0, 0.0, 10.0);
    assert_eq!(road.deck_over(p, (col, row)), Some(8.0));
    assert!(road.reaches(col, row));
    // No deck segment is the node's road: the nearest is the lower road.
    let cover = road.cover(p, (col, row), 0.0, &blend(DEFAULT_GAP_FILL_M), 0.0);
    assert_eq!(cover.nearest.map(|n| n.road_height_m), Some(0.0));
    // Far from the deck, nothing over a node.
    assert_eq!(road.deck_over(Vec3::new(-60.0, 0.0, 0.0), (40, 80)), None);
}

#[test]
fn fill_line_leaves_decks_out() {
    // No decks: the chords of the whole line, all joined.
    let plain = hairpin();
    let (line, joins) = fill_line(&plain, &Overpasses::find(&plain));
    assert_eq!(line, chords(&plain, CHORD_M));
    assert!(joins.len() + 1 == line.len() && joins.iter().all(|&j| j));
    // With the deck: the stretch on the ground on its own, so no chord is on the deck.
    let samples = bridged();
    let decks = Overpasses::find(&samples);
    let (line, joins) = fill_line(&samples, &decks);
    // One stretch on the ground (round the loop past the start), so every chord joins.
    assert!(joins.len() + 1 == line.len() && joins.iter().all(|&j| j));
    assert!(
        line.iter()
            .all(|s| s.position.y < 8.0 || s.position.z.abs() > 20.0)
    );
}

#[test]
fn fill_line_breaks_between_stretches_on_the_ground() {
    // The bridged loop twice over, 400 m apart: two decks, so two stretches on the
    // ground and one break between them.
    let mut found = bridged();
    found.truncate(found.len() - 1);
    found.extend(bridged()[1..].iter().map(|s| RoadSample {
        position: s.position + Vec3::new(400.0, 0.0, 0.0),
        shape: None,
        ..*s
    }));
    found.push(found[0]);
    let two = Overpasses::find(&found);
    assert_eq!(two.runs(true).len(), 2);
    let (line, joins) = fill_line(&found, &two);
    assert_eq!(joins.len() + 1, line.len());
    assert_eq!(joins.iter().filter(|&&j| !j).count(), 1);
}

#[test]
fn alongside_is_between_the_ends_only() {
    let (a, b) = (sample(0.0, 0.0), sample(10.0, 0.0));
    assert!(alongside(&a, &b, Vec3::new(5.0, 0.0, 3.0)));
    assert!(alongside(&a, &b, Vec3::new(10.0, 0.0, -3.0)));
    assert!(!alongside(&a, &b, Vec3::new(-0.5, 0.0, 0.0)));
    assert!(!alongside(&a, &b, Vec3::new(11.0, 0.0, 0.0)));
}
