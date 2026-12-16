//! Unit tests for the land's falling edge (T-217).

use super::{DROP_COMPLETE_SHARE, Edge};
use crate::ground::land::LandSpec;
use crate::ground::land::tests::small;

/// An edge round a 10 m box: 20 m margin, 40 m skirt, 8 m drop.
fn edge() -> Edge {
    Edge::new(
        (0.0, 0.0),
        (10.0, 10.0),
        &LandSpec {
            skirt_m: 40.0,
            skirt_drop_m: 8.0,
            ..small()
        },
    )
}

#[test]
fn the_playable_box_is_the_seams_box_plus_the_margin() {
    let e = edge();
    assert_eq!((e.lo, e.hi), ((-20.0, -20.0), (30.0, 30.0)));
}

#[test]
fn outside_distance_is_zero_inside_and_square_beyond() {
    let e = edge();
    assert_eq!(e.outside_m((5.0, 5.0)), 0.0);
    assert_eq!(e.outside_m((30.0, 0.0)), 0.0);
    assert_eq!(e.outside_m((40.0, 0.0)), 10.0);
    // A corner is measured by its larger gap, not the diagonal.
    assert_eq!(e.outside_m((40.0, 35.0)), 10.0);
    assert_eq!(e.outside_m((-25.0, 5.0)), 5.0);
}

#[test]
fn the_land_does_not_sink_inside_the_box() {
    assert_eq!(edge().drop_at((30.0, 30.0)), 0.0);
    assert_eq!(edge().drop_at((0.0, 0.0)), 0.0);
}

#[test]
fn the_land_sinks_smoothly_to_the_full_drop() {
    let e = edge();
    let full = 40.0 * DROP_COMPLETE_SHARE;
    // Halfway along the fall is half the drop; the end and beyond are the whole drop.
    assert!((e.drop_at((30.0 + full / 2.0, 0.0)) - 4.0).abs() < 1e-9);
    assert!((e.drop_at((30.0 + full, 0.0)) - 8.0).abs() < 1e-9);
    assert!((e.drop_at((30.0 + 40.0, 0.0)) - 8.0).abs() < 1e-9);
    // It only ever goes down as it goes out.
    let mut last = 0.0;
    for step in 0..=40 {
        let d = e.drop_at((30.0 + f64::from(step), 0.0));
        assert!(d >= last);
        last = d;
    }
}

#[test]
fn no_skirt_means_no_drop() {
    let none = Edge::new((0.0, 0.0), (10.0, 10.0), &small());
    assert_eq!(none.skirt_m, 0.0);
    assert_eq!(none.drop_at((500.0, 500.0)), 0.0);
}

#[test]
fn a_negative_or_unreal_skirt_is_a_bad_spec() {
    for bad in [
        LandSpec {
            skirt_m: -1.0,
            ..small()
        },
        LandSpec {
            skirt_drop_m: f64::NAN,
            ..small()
        },
    ] {
        assert!(bad.check().is_err());
    }
    assert!(LandSpec::default().check().is_ok());
}
