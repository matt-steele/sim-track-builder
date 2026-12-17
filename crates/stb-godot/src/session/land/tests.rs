//! Unit tests for the parent module.
use super::*;
use stb_core::ground::Relief;

#[test]
fn points_are_added_listed_picked_and_edited() {
    // Add two points, then pick, move, raise, resize and remove one.
    let mut session = Session::default();
    let first = session.add_land_point_at([10.0, 20.0]).unwrap();
    let second = session.add_land_point_at([100.0, 20.0]).unwrap();
    let views = session.land_points();
    assert_eq!(views.len(), 2);
    assert_eq!(views[0].id, first);
    assert_eq!(views[0].number, 1);
    assert_eq!(views[0].at, [10.0, 20.0]);
    assert_eq!(views[0].height_m, NEW_POINT_HEIGHT_M);
    assert_eq!(views[0].radius_m, DEFAULT_RADIUS_M);
    // The default radius is under the pointed limit, so the view says so.
    assert!(views[0].pointed);
    // Picking takes the nearest within reach.
    assert_eq!(
        session.land_point_at([12.0, 21.0], 5.0),
        Some(first.clone())
    );
    assert_eq!(
        session.land_point_at([98.0, 20.0], 5.0),
        Some(second.clone())
    );
    assert_eq!(session.land_point_at([55.0, 20.0], 5.0), None);
    // With both in reach, the nearer one wins.
    assert_eq!(
        session.land_point_at([60.0, 20.0], 100.0),
        Some(second.clone())
    );
    session.move_land_point(&first, [30.0, -5.0]).unwrap();
    session.set_land_height(&first, -3.0).unwrap();
    session.set_land_radius(&first, 80.0).unwrap();
    let moved = &session.land_points()[0];
    assert_eq!(
        (moved.at, moved.height_m, moved.radius_m),
        ([30.0, -5.0], -3.0, 80.0)
    );
    // A radius at the limit is no longer pointed.
    assert!(moved.pointed);
    session
        .set_land_radius(&first, stb_core::ground::POINTED_RADIUS_M)
        .unwrap();
    assert!(!session.land_points()[0].pointed);
    session.remove_land_point(&second).unwrap();
    assert_eq!(session.land_points().len(), 1);
}

#[test]
fn refused_edits_say_why() {
    let mut session = Session::default();
    let id = session.add_land_point_at([0.0, 0.0]).unwrap();
    assert!(
        session
            .set_land_radius(&id, 1.0)
            .unwrap_err()
            .contains("radius")
    );
    assert!(
        session
            .set_land_height(&id, 1e9)
            .unwrap_err()
            .contains("height")
    );
    assert!(
        session
            .move_land_point("t99", [0.0, 0.0])
            .unwrap_err()
            .contains("t99")
    );
    assert!(session.remove_land_point("t99").is_err());
    assert!(session.add_land_point_at([1e9, 0.0]).is_err());
}

#[test]
fn falloff_settings_are_read_set_and_refused_when_out_of_range() {
    let mut session = Session::default();
    assert_eq!(session.land_blend(), LandBlend::default());
    let gentle = LandBlend {
        width_m: 40.0,
        max_slope: 0.3,
        gap_fill_m: 0.0,
    };
    session.set_land_blend(gentle).unwrap();
    assert_eq!(session.land_blend(), gentle);
    let bad = LandBlend {
        width_m: 1.0,
        ..gentle
    };
    assert!(
        session
            .set_land_blend(bad)
            .unwrap_err()
            .contains("falloff width")
    );
    assert_eq!(session.land_blend(), gentle);
}

#[test]
fn relief_is_read_set_cleared_and_refused_when_out_of_range() {
    // Off at first; on with settings; a bad value refused with the old kept; off again.
    let mut session = Session::default();
    assert_eq!(session.relief(), None);
    let hills = Relief {
        height_m: 25.0,
        ..Relief::default()
    };
    session.set_relief(Some(hills)).unwrap();
    assert_eq!(session.relief(), Some(hills));
    let bad = Relief {
        roughness: 2.0,
        ..hills
    };
    assert!(
        session
            .set_relief(Some(bad))
            .unwrap_err()
            .contains("roughness")
    );
    assert_eq!(session.relief(), Some(hills));
    session.set_relief(None).unwrap();
    assert_eq!(session.relief(), None);
}
