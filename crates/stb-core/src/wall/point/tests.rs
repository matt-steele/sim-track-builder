//! Unit tests for the parent module.
use super::*;

#[test]
fn a_level_curve_holds_its_gap_everywhere() {
    let c = OffsetCurve::level(3.0);
    assert_eq!((c.at(0.0), c.at(40.0), c.at(-5.0)), (3.0, 3.0, 3.0));
}

#[test]
fn no_points_makes_a_level_curve() {
    assert_eq!(OffsetCurve::new(3.0, 100.0, &[]), OffsetCurve::level(3.0));
}

#[test]
fn the_curve_keeps_the_end_gap_and_passes_through_points() {
    let c = OffsetCurve::new(3.0, 100.0, &[(50.0, 9.0)]);
    assert!((c.at(0.0) - 3.0).abs() < 1e-9);
    assert!((c.at(100.0) - 3.0).abs() < 1e-9);
    assert!((c.at(50.0) - 9.0).abs() < 1e-9);
}

#[test]
fn the_curve_never_overshoots_its_points() {
    let c = OffsetCurve::new(3.0, 100.0, &[(30.0, 9.0), (70.0, 9.0)]);
    for k in 0..=100 {
        let g = c.at(f64::from(k));
        assert!((3.0 - 1e-9..=9.0 + 1e-9).contains(&g), "gap {g} at {k}");
    }
}

#[test]
fn points_at_one_place_fall_back_to_the_level_gap() {
    let c = OffsetCurve::new(3.0, 100.0, &[(50.0, 9.0), (50.0, 5.0)]);
    assert_eq!(c.at(50.0), 3.0);
}

#[test]
fn a_point_remembers_its_station_and_gap() {
    let p = WallPoint::new(Station::new("e1", 0.5), 7.0);
    assert_eq!((p.station.fraction, p.offset_m), (0.5, 7.0));
}
