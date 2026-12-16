//! Unit tests for the parent module.
use super::*;
use crate::surface::CrossProfile;
use crate::terrain::GridSpec;

/// Tolerance for heights stored as `f32`.
const EPS: f64 = 1e-4;

/// A 101 x 41 grid at 1 m spacing from (-50, -20), all at `height`.
fn field(height: f64) -> Heightfield {
    let spec = GridSpec {
        origin_x: -50.0,
        origin_z: -20.0,
        spacing_m: 1.0,
        cols: 101,
        rows: 41,
    };
    Heightfield::flat(spec, height).unwrap()
}

/// A straight road along X at z = 0, 10 m wide, rising from 0 m at x = -40 to 4 m at x = 40.
fn road() -> Vec<RoadSample> {
    [-40.0, 0.0, 40.0]
        .into_iter()
        .map(|x| RoadSample {
            position: Vec3::new(x, (x + 40.0) / 20.0, 0.0),
            half_width_m: 5.0,
            cross_slope: 0.0,
            profile: CrossProfile::FLAT,
            shape: None,
        })
        .collect()
}

/// A 2 m shoulder, 10 m blend and no sink, for round numbers.
fn spec() -> ConformSpec {
    ConformSpec {
        shoulder_m: 2.0,
        blend_m: 10.0,
        // Fixed width, so the round numbers hold for any height difference.
        max_blend_m: 0.0,
        max_slope: 0.0,
        gap_fill_m: 0.0,
        sink_m: 0.0,
    }
}

/// Node index for world point (x, z) on [`field`].
fn node(x: f64, z: f64) -> (usize, usize) {
    ((x + 50.0) as usize, (z + 20.0) as usize)
}

/// Height of [`field`] at world node (x, z).
fn at(hf: &Heightfield, x: f64, z: f64) -> f64 {
    let (c, r) = node(x, z);
    hf.height(c, r)
}

#[test]
fn default_spec_has_a_small_sink() {
    // The defaults keep the ground just under the road.
    let d = ConformSpec::default();
    assert!(d.sink_m > 0.0 && d.sink_m < 0.1);
    assert!(d.shoulder_m > 0.0 && d.blend_m > d.shoulder_m);
}

#[test]
fn ground_is_level_with_the_road_and_shoulder() {
    // Under the road and its shoulder (up to 7 m from the centre) the ground takes the road's height.
    let mut hf = field(10.0);
    conform_to_road(&mut hf, &road(), &spec());
    for (x, z) in [(0.0, 0.0), (20.0, 4.0), (-20.0, -7.0), (40.0, 0.0)] {
        let want = (x + 40.0) / 20.0;
        assert!((at(&hf, x, z) - want).abs() < EPS, "at {x},{z}");
    }
}

#[test]
fn ground_blends_back_and_far_ground_is_untouched() {
    // Halfway through the blend the ground is halfway between road and natural height.
    let mut hf = field(10.0);
    conform_to_road(&mut hf, &road(), &spec());
    let mid = at(&hf, 0.0, 12.0);
    // Road 2 m, natural 10 m: halfway is 6 m.
    assert!((mid - 6.0).abs() < EPS);
    // Heights rise steadily through the blend.
    let heights: Vec<f64> = (7..=17).map(|z| at(&hf, 0.0, f64::from(z))).collect();
    assert!(heights.windows(2).all(|w| w[1] >= w[0]));
    // Past the blend nothing changes, on either side.
    assert_eq!(at(&hf, 0.0, 18.0), 10.0);
    assert_eq!(at(&hf, 0.0, -20.0), 10.0);
}

#[test]
fn sink_lowers_the_level_ground() {
    // The ground sits sink_m under the road.
    let mut hf = field(10.0);
    let s = ConformSpec {
        sink_m: 0.25,
        ..spec()
    };
    conform_to_road(&mut hf, &road(), &s);
    assert!((at(&hf, 0.0, 0.0) - (2.0 - 0.25)).abs() < EPS);
}

#[test]
fn zero_blend_is_a_hard_edge() {
    // With no blend the shoulder steps straight back to the natural height.
    let mut hf = field(10.0);
    let s = ConformSpec {
        blend_m: 0.0,
        ..spec()
    };
    conform_to_road(&mut hf, &road(), &s);
    assert!((at(&hf, 0.0, 7.0) - 2.0).abs() < EPS);
    assert_eq!(at(&hf, 0.0, 8.0), 10.0);
}

#[test]
fn repeated_and_lone_samples_are_harmless() {
    // A level road at -1 m.
    let mut hf = field(0.0);
    let low = RoadSample {
        position: Vec3::new(-30.0, -1.0, 0.0),
        half_width_m: 3.0,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
        shape: None,
    };
    let high = RoadSample {
        position: Vec3::new(30.0, -1.0, 0.0),
        half_width_m: 3.0,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
        shape: None,
    };
    // A zero-length segment (repeated sample) and a lone sample add nothing odd.
    conform_to_road(&mut hf, &[low, high, high], &spec());
    assert!((at(&hf, 0.0, 0.0) + 1.0).abs() < EPS);
    let before = hf.clone();
    conform_to_road(&mut hf, &[low], &spec());
    conform_to_road(&mut hf, &[], &spec());
    assert_eq!(hf, before);
}

#[test]
fn roads_off_the_grid_change_nothing() {
    // A road entirely outside the grid's box.
    let mut hf = field(3.0);
    let far: Vec<RoadSample> = [500.0, 600.0]
        .into_iter()
        .map(|x| RoadSample {
            position: Vec3::new(x, 0.0, 500.0),
            half_width_m: 5.0,
            cross_slope: 0.0,
            profile: CrossProfile::FLAT,
            shape: None,
        })
        .collect();
    conform_to_road(&mut hf, &far, &spec());
    assert_eq!(hf, field(3.0));
}

#[test]
fn banked_roads_tilt_the_ground_and_hold_the_edge_height_beyond() {
    // A level road along +X banked 10% towards its left (-Z): 0.3 m up 3 m left, 0.5 m at and past the edge.
    let mut hf = field(0.0);
    let banked: Vec<RoadSample> = [-40.0, 40.0]
        .into_iter()
        .map(|x| RoadSample {
            position: Vec3::new(x, 0.0, 0.0),
            half_width_m: 5.0,
            cross_slope: 0.1,
            profile: CrossProfile::FLAT,
            shape: None,
        })
        .collect();
    conform_to_road(&mut hf, &banked, &spec());
    assert!((at(&hf, 0.0, -3.0) - 0.3).abs() < EPS);
    assert!((at(&hf, 0.0, -7.0) - 0.5).abs() < EPS);
    assert!((at(&hf, 0.0, 6.0) + 0.5).abs() < EPS);
}

#[test]
fn at_a_crossing_the_lower_road_wins() {
    // A road at 6 m crosses over one at 0 m; under both, the ground follows the lower one.
    let sample = |x: f64, z: f64, y: f64| RoadSample {
        position: Vec3::new(x, y, z),
        half_width_m: 5.0,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
        shape: None,
    };
    // One road: along X at 0 m, climbing round to 6 m, then back across itself on a bridge.
    let path = [
        sample(-40.0, 0.0, 0.0),
        sample(40.0, 0.0, 0.0),
        sample(0.0, 19.0, 6.0),
        sample(0.0, -19.0, 6.0),
    ];
    let mut both = field(0.0);
    conform_to_road(&mut both, &path, &spec());
    assert!(at(&both, 0.0, 0.0).abs() < EPS);
    assert!(at(&both, 1.0, -2.0).abs() < EPS);
    // Off the low road, under the bridge only, the ground follows the low road (T-129).
    assert!(at(&both, 0.0, -15.0).abs() < EPS);
    // The tie-break itself: covered both ways, lower wins; otherwise the nearer.
    let ring = Ring {
        segments: 5,
        closed: false,
    };
    let on = |h, segment| Nearest {
        beyond_edge_m: -1.0,
        road_height_m: h,
        centre_distance_m: 4.0,
        toward: (1.0, 0.0),
        length_m: 4.0,
        facing: 1.0,
        segment,
        shape: None,
        slope: 0.0,
    };
    assert!(closer(&on(0.0, 0), &on(6.0, 3), ring) && !closer(&on(6.0, 3), &on(0.0, 0), ring));
    let off = Nearest {
        beyond_edge_m: 2.0,
        road_height_m: 0.0,
        centre_distance_m: 7.0,
        toward: (1.0, 0.0),
        length_m: 4.0,
        facing: 1.0,
        segment: 0,
        shape: None,
        slope: 0.0,
    };
    assert!(closer(&on(6.0, 3), &off, ring));
}

#[test]
fn samples_come_from_frames() {
    // A frame's centre, mean half-width and banking carry over.
    let f = Frame::flat(
        Vec3::new(1.0, 2.0, 3.0),
        Vec3::new(1.0, 0.0, 0.0),
        0.0,
        4.0,
        6.0,
    )
    .with_cross_slope(0.05);
    let s = RoadSample::from_frame(&f);
    assert_eq!(
        (s.position, s.half_width_m, s.cross_slope),
        (f.position, 5.0, 0.05)
    );
}

#[test]
fn crowned_roads_drop_the_ground_at_their_edges() {
    // A 2% crown on a 10 m road: the edges 10 cm below the centre, held beyond them.
    use crate::surface::{Pivot, ProfileCurve, ProfilePreset};
    let crown = ProfileCurve::new(&ProfilePreset::Crowned.points(), Pivot::Centre)
        .unwrap()
        .columns();
    let mut hf = field(0.0);
    let crowned: Vec<RoadSample> = [-40.0, 40.0]
        .into_iter()
        .map(|x| RoadSample {
            position: Vec3::new(x, 0.0, 0.0),
            half_width_m: 5.0,
            cross_slope: 0.0,
            profile: crown,
            shape: None,
        })
        .collect();
    conform_to_road(&mut hf, &crowned, &spec());
    assert!(at(&hf, 0.0, 0.0).abs() < EPS);
    assert!((at(&hf, 0.0, -7.0) + 0.1).abs() < EPS);
    assert!((at(&hf, 0.0, 7.0) + 0.1).abs() < EPS);
}

#[test]
fn ground_under_a_deck_is_well_clear_or_meets_it() {
    // 8 m deck: ground at 2 m stays, ground at 6 m or 9 m meets the deck under its surface.
    assert_eq!(under_deck(2.0, 8.0, 0.05), 2.0);
    assert_eq!(under_deck(8.0 - OVERPASS_CLEARANCE_M, 8.0, 0.05), 5.0);
    assert_eq!(under_deck(6.0, 8.0, 0.05), 7.95);
    assert_eq!(under_deck(9.0, 8.0, 0.05), 7.95);
}

#[test]
fn a_road_sample_with_a_shape_holds_its_edge_height_that_far_then_slopes() {
    // The road at 0..4 m along X; ground at 6 m. With a 6 m hold and 8 m falloff the
    // ground beside the road is the road's height 6 m out, and the natural ground 14 m out.
    let shaped: Vec<RoadSample> = road()
        .into_iter()
        .map(|s| {
            s.with_shape(Some(crate::terrain::SeamShape {
                hold_m: 6.0,
                falloff_m: 8.0,
            }))
        })
        .collect();
    let mut hf = field(6.0);
    conform_to_road(&mut hf, &shaped, &spec());
    let at = |x: f64, z: f64| at(&hf, x, z);
    // At x = 0 the road is 2 m high; its edge is at z = 5.
    assert!((at(0.0, 9.0) - 2.0).abs() < 1e-3, "{}", at(0.0, 9.0));
    assert!((at(0.0, 20.0) - 6.0).abs() < 1e-3);
    let between = at(0.0, 16.0);
    assert!(between > 2.0 && between < 6.0);
}

#[test]
fn with_shape_sets_and_clears_a_samples_shape() {
    let sample = road()[0];
    let shape = crate::terrain::SeamShape::default();
    assert_eq!(sample.with_shape(Some(shape)).shape, Some(shape));
    assert_eq!(sample.with_shape(Some(shape)).with_shape(None).shape, None);
}

#[test]
fn a_shaped_segments_reach_is_its_hold_plus_falloff() {
    let shape = crate::terrain::SeamShape {
        hold_m: 6.0,
        falloff_m: 8.0,
    };
    let s = road();
    let blend = spec().blend();
    let plain = segment_reach_m(&blend, &s[0], &s[1], (0.0, 6.0));
    let shaped = segment_reach_m(&blend, &s[0].with_shape(Some(shape)), &s[1], (0.0, 6.0));
    assert_eq!(shaped, 14.0);
    assert_ne!(plain, shaped);
}

#[test]
fn outward_slope_is_the_banking_signed_away_from_the_road() {
    // Banking rises 10 % to the left: outward on the left, downward on the right.
    assert!((outward_slope(0.1, &CrossProfile::FLAT, 7.0, 5.0) - 0.1).abs() < EPS);
    assert!((outward_slope(0.1, &CrossProfile::FLAT, -7.0, 5.0) + 0.1).abs() < EPS);
    // A level flat road has none.
    assert_eq!(outward_slope(0.0, &CrossProfile::FLAT, 3.0, 5.0), 0.0);
}

#[test]
fn a_shaped_banked_road_carries_its_tangent_over_the_hold() {
    // A road banked 10 % towards its left (-Z), land held 6 m then eased over 4 m.
    let shape = SeamShape {
        hold_m: 6.0,
        falloff_m: 4.0,
    };
    let mut hf = field(0.0);
    let banked: Vec<RoadSample> = [-40.0, 40.0]
        .into_iter()
        .map(|x| RoadSample {
            position: Vec3::new(x, 0.0, 0.0),
            half_width_m: 5.0,
            cross_slope: 0.1,
            profile: CrossProfile::FLAT,
            shape: Some(shape),
        })
        .collect();
    conform_to_road(&mut hf, &banked, &spec());
    // Left (-Z) edge is 0.5 m up; 4 m further out the land is 0.4 m higher on the tangent.
    assert!((at(&hf, 0.0, -9.0) - 0.9).abs() < EPS);
    // The right edge is 0.5 m down; the land keeps falling at 10 % beyond it.
    assert!((at(&hf, 0.0, 9.0) + 0.9).abs() < EPS);
}
