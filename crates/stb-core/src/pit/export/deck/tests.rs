//! Unit tests for finding a pit lane's bridge decks.

use super::*;
use crate::pit::build_pit;
use crate::pit::test_support::{crossing_lane, ids, stadium};

/// The crossing lane, built.
fn shape() -> PitShape {
    build_pit(&crossing_lane(), &ids(), &stadium()).unwrap()
}

/// The stadium's first straight as level road along plan y = 0, 12 m wide.
struct Straight;

impl crate::pit::PitGround for Straight {
    /// Level everywhere.
    fn height(&self, _x: f64, _y: f64) -> f64 {
        0.0
    }

    /// Beyond 6 m either side of the centre line.
    fn off_road_m(&self, _x: f64, y: f64) -> f64 {
        (y.abs() - 6.0).max(0.0)
    }
}

#[test]
fn a_raise_is_read_between_the_samples_either_side() {
    let shape = shape();
    let mut raises = vec![0.0; shape.samples.len()];
    raises[11] = 2.0;
    let s = f64::midpoint(shape.samples[10].s, shape.samples[11].s);
    assert!((raise_at(&shape, &raises, s) - 1.0).abs() < 1e-9);
    assert_eq!(raise_at(&shape, &raises, -10.0), 0.0);
    assert_eq!(raise_at(&shape, &[3.0], 5.0), 3.0);
    assert_eq!(raise_at(&shape, &[], 5.0), 0.0);
}

#[test]
fn only_a_raised_lane_near_the_road_is_a_deck() {
    let shape = shape();
    let n = shape.samples.len();
    assert!(decks(&shape, &vec![0.0; n], &Straight).is_empty());
    // Raised high everywhere: decks near the road, but not out by the far body.
    let high = decks(&shape, &vec![5.0; n], &Straight);
    let c = shape.crossings[0];
    assert!(high[c.first..=c.last].iter().all(|&d| d));
    let fall = SPAN_SHOULDER_M + 5.0 / SPAN_SLOPE;
    let far = shape
        .samples
        .iter()
        .position(|p| p.pose.y.abs() - 6.0 - p.half_width > fall);
    assert!(far.is_some_and(|i| !high[i]));
    // Raised under the clearance, it is an embankment.
    assert!(decks(&shape, &vec![OVERPASS_CLEARANCE_M - 0.1; n], &Straight).is_empty());
}
