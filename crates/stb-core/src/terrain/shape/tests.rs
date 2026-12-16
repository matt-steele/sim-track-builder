//! Unit tests for the parent module.
use super::*;

/// A shape of `hold` and `falloff`.
fn shape(hold_m: f64, falloff_m: f64) -> SeamShape {
    SeamShape { hold_m, falloff_m }
}

#[test]
fn defaults_are_twenty_five_feet_each() {
    let d = SeamShape::default();
    assert_eq!((d.hold_m, d.falloff_m), (7.5, 7.5));
    assert!(d.check().is_ok());
}

#[test]
fn check_refuses_negative_huge_and_nan() {
    for bad in [
        shape(-1.0, 5.0),
        shape(5.0, 91.0),
        shape(f64::NAN, 5.0),
        shape(5.0, f64::NAN),
    ] {
        assert!(bad.check().is_err());
    }
    assert!(shape(0.0, 0.0).check().is_ok());
    assert!(shape(5.0, 100.0).check().unwrap_err().contains("falloff"));
}

#[test]
fn reach_is_hold_plus_falloff() {
    assert_eq!(shape(15.0, 7.0).reach_m(), 22.0);
}

#[test]
fn strength_holds_then_eases_to_nothing_and_never_rises() {
    let s = shape(10.0, 20.0);
    assert_eq!(s.strength(0.0), 1.0);
    assert_eq!(s.strength(10.0), 1.0);
    assert!((s.strength(20.0) - 0.5).abs() < 1e-12);
    assert_eq!(s.strength(30.0), 0.0);
    assert_eq!(s.strength(99.0), 0.0);
    // Monotone: the land never climbs back up past the edge's height.
    let samples: Vec<f64> = (0..=40).map(|i| s.strength(f64::from(i))).collect();
    assert!(samples.windows(2).all(|w| w[1] <= w[0]));
}

#[test]
fn zero_falloff_is_a_cliff_at_the_hold() {
    let cliff = shape(0.0, 0.0);
    assert_eq!(cliff.strength(0.0), 1.0);
    assert_eq!(cliff.strength(0.01), 0.0);
    let bench = shape(5.0, 0.0);
    assert_eq!((bench.strength(5.0), bench.strength(5.1)), (1.0, 0.0));
}

#[test]
fn mixed_eases_between_two_shapes() {
    let (a, b) = (shape(0.0, 10.0), shape(20.0, 30.0));
    assert_eq!(a.mixed(&b, 0.0), a);
    assert_eq!(a.mixed(&b, 1.0), b);
    assert_eq!(a.mixed(&b, 0.5), shape(10.0, 20.0));
}

#[test]
fn a_profile_with_no_markers_is_the_default_everywhere() {
    let p = ShapeProfile::new(shape(7.5, 7.5), Vec::new(), 100.0, true);
    assert_eq!(p.at(33.0), shape(7.5, 7.5));
    assert!(p.is_uniform());
}

#[test]
fn an_open_profile_holds_its_end_shapes_and_mixes_between() {
    let (a, b) = (shape(5.0, 5.0), shape(25.0, 15.0));
    let p = ShapeProfile::new(
        SeamShape::default(),
        vec![(80.0, b), (20.0, a)],
        100.0,
        false,
    );
    assert_eq!(p.at(0.0), a);
    assert_eq!(p.at(20.0), a);
    assert_eq!(p.at(50.0), shape(15.0, 10.0));
    assert_eq!(p.at(100.0), b);
    assert!(!p.is_uniform());
}

#[test]
fn a_circuit_mixes_from_the_last_marker_round_to_the_first() {
    let (a, b) = (shape(0.0, 0.0), shape(20.0, 20.0));
    let p = ShapeProfile::new(
        SeamShape::default(),
        vec![(10.0, a), (60.0, b)],
        100.0,
        true,
    );
    // Half way from 60 (b) round past 100 to 110 (a) is 85.
    assert_eq!(p.at(85.0), shape(10.0, 10.0));
    // Before the first marker is on the same wrapped stretch: 105 is 5 into it.
    let early = p.at(5.0);
    assert!((early.hold_m - p.at(105.0 - 100.0).hold_m).abs() < 1e-12);
    assert!(early.hold_m > 0.0 && early.hold_m < 20.0);
    assert_eq!(p.at(10.0), a);
}

#[test]
fn a_single_marker_circuit_is_that_shape_everywhere() {
    let a = shape(3.0, 4.0);
    let p = ShapeProfile::new(SeamShape::default(), vec![(10.0, a)], 100.0, true);
    assert_eq!(p.at(70.0), a);
}

#[test]
fn a_profile_of_default_markers_is_uniform() {
    let d = SeamShape::default();
    let p = ShapeProfile::new(d, vec![(1.0, d), (5.0, d)], 10.0, false);
    assert!(p.is_uniform());
}
