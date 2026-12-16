//! Unit tests for the land's hold, falloff and tangent beside a road with a shape (T-228).
use super::tests::{EPS, at, field, road, spec};
use super::*;
use crate::surface::CrossProfile;
use crate::terrain::SeamShape;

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
