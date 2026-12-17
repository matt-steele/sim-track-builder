//! Unit tests for the parent module.
use super::*;

/// A shape of `hold` and `falloff`.
fn shape(hold_m: f64, falloff_m: f64) -> SeamShape {
    SeamShape { hold_m, falloff_m }
}

#[test]
fn the_default_shape_is_off_until_set_and_refuses_bad_distances() {
    let mut session = Session::default();
    assert_eq!(session.land_shape(), None);
    session.set_land_shape(Some(shape(9.0, 4.0))).unwrap();
    assert_eq!(session.land_shape(), Some(shape(9.0, 4.0)));
    assert!(session.set_land_shape(Some(shape(-1.0, 4.0))).is_err());
    session.set_land_shape(None).unwrap();
    assert_eq!(session.land_shape(), None);
}

#[test]
fn a_fit_makes_automatic_points_and_turns_the_shape_on() {
    let mut session = Session::default();
    let report = session
        .fit_to_terrain(&FitSpec::default(), shape(7.5, 7.5), false)
        .unwrap();
    // The default track is on flat ground, so only the ends are needed.
    assert!(report.created >= 2);
    assert_eq!(report.manual, 0);
    // Flat ground has nothing steep to report.
    assert_eq!(
        (report.steep, report.steep_start_m, report.steep_grade),
        (0, 0.0, 0.0)
    );
    assert_eq!(session.land_shape(), Some(shape(7.5, 7.5)));
    assert_eq!(session.elevation_points().len(), report.created);
    let bad = FitSpec {
        band_m: -1.0,
        ..FitSpec::default()
    };
    assert!(
        session
            .fit_to_terrain(&bad, shape(7.5, 7.5), false)
            .is_err()
    );
}

#[test]
fn a_markers_own_shape_is_set_listed_and_cleared() {
    let mut session = Session::default();
    session
        .fit_to_terrain(&FitSpec::default(), shape(7.5, 7.5), false)
        .unwrap();
    let id = session.elevation_points()[0].id.clone();
    session
        .set_elevation_shape(&id, Some(20.0), Some(5.0))
        .unwrap();
    let view = &session.elevation_points()[0];
    assert_eq!((view.hold_m, view.falloff_m), (Some(20.0), Some(5.0)));
    assert!(session.set_elevation_shape(&id, Some(-4.0), None).is_err());
    assert!(session.set_elevation_shape("h99", None, None).is_err());
    session.set_elevation_shape(&id, None, None).unwrap();
    assert_eq!(session.elevation_points()[0].hold_m, None);
}
