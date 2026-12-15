//! Unit tests for the parent module.
use super::*;
use crate::surface::CrossProfile;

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
        })
        .collect()
}

/// A 2 m shoulder, 10 m blend and no sink, for round numbers.
fn spec() -> ConformSpec {
    ConformSpec {
        shoulder_m: 2.0,
        blend_m: 10.0,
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
    };
    let high = RoadSample {
        position: Vec3::new(30.0, -1.0, 0.0),
        half_width_m: 3.0,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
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
        })
        .collect();
    conform_to_road(&mut hf, &far, &spec());
    assert_eq!(hf, field(3.0));
}

#[test]
fn node_box_rounds_inwards_and_clamps() {
    // Nodes inside (-2.5, -1.5)..(3.5, 2.2): columns 48..=53, rows 19..=22.
    let hf = field(0.0);
    let (c, r) = node_box(hf.spec(), [-2.5, -1.5], [3.5, 2.2]).unwrap();
    assert_eq!((c, r), (48..=53, 19..=22));
    // A box hanging over the edge is clamped; a box beside the grid is None.
    let (c, _) = node_box(hf.spec(), [-80.0, 0.0], [-49.0, 1.0]).unwrap();
    assert_eq!(c, 0..=1);
    assert_eq!(node_box(hf.spec(), [-80.0, 0.0], [-60.0, 1.0]), None);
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
    // Off the low road, under the bridge only, the ground rises to the deck.
    assert!((at(&both, 0.0, -15.0) - 6.0).abs() < EPS);
    // The tie-break itself: covered both ways, lower wins; otherwise the nearer.
    let ring = Ring {
        segments: 5,
        closed: false,
    };
    let on = |h, segment| Nearest {
        beyond_edge_m: -1.0,
        road_height_m: h,
        centre_distance_m: 4.0,
        segment,
    };
    assert!(closer(&on(0.0, 0), &on(6.0, 3), ring) && !closer(&on(6.0, 3), &on(0.0, 0), ring));
    let off = Nearest {
        beyond_edge_m: 2.0,
        road_height_m: 0.0,
        centre_distance_m: 7.0,
        segment: 0,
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
        })
        .collect();
    conform_to_road(&mut hf, &crowned, &spec());
    assert!(at(&hf, 0.0, 0.0).abs() < EPS);
    assert!((at(&hf, 0.0, -7.0) + 0.1).abs() < EPS);
    assert!((at(&hf, 0.0, 7.0) + 0.1).abs() < EPS);
}

/// A road along X at z = 0, `half` m half-width, climbing `grade` m per metre, sampled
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
            }
        })
        .collect()
}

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
        sink_m: 0.0,
    };
    conform_to_road(&mut hf, &steep_road(grade, 5.0), &spec);
    // Along the road's edge and a metre past it, the ground meets the road's height.
    // (Stopping short of the road's ends, where the grid clamps to the last sample.)
    for k in 0..90 {
        let x = -45.0 + f64::from(k);
        for z in [0.0, 3.0, 5.0, 6.0] {
            let want = (x + 50.0) * grade;
            assert!((hf.sample(x, z) - want).abs() < 0.02, "at {x},{z}");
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
