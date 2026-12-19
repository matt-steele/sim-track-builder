//! Unit tests for the parent module.
use super::*;

/// A straight 10 m line east, then 10 m south.
fn corner() -> Vec<MapPoint> {
    vec![
        MapPoint::new(0.0, 0.0),
        MapPoint::new(10.0, 0.0),
        MapPoint::new(10.0, 10.0),
    ]
}

/// A concrete wall along `points`.
fn wall(points: Vec<MapPoint>) -> FreeWall {
    FreeWall::new("f1", WallKind::Concrete, points)
}

#[test]
fn points_measure_their_distance() {
    assert!((MapPoint::new(0.0, 0.0).distance(&MapPoint::new(3.0, 4.0)) - 5.0).abs() < 1e-12);
}

#[test]
fn a_new_wall_takes_the_kind_height_and_checks() {
    let w = wall(corner());
    assert_eq!(w.height_m, WallKind::Concrete.default_height_m());
    assert_eq!(w.check(), Ok(()));
    assert!((w.length_m() - 20.0).abs() < 1e-9);
}

#[test]
fn bad_heights_and_lines_are_refused() {
    let mut w = wall(corner());
    w.height_m = 99.0;
    assert_eq!(w.check(), Err(WallError::BadHeight(99.0)));
    let one = wall(vec![MapPoint::new(0.0, 0.0)]);
    assert_eq!(
        one.check(),
        Err(WallError::Free(FreeWallError::TooFewPoints(1)))
    );
}

#[test]
fn check_line_names_each_fault() {
    let many = vec![MapPoint::new(0.0, 0.0); MAX_FREE_POINTS + 1];
    assert_eq!(check_line(&many), Err(FreeWallError::TooManyPoints));
    let far = [MapPoint::new(0.0, 0.0), MapPoint::new(f64::NAN, 5.0)];
    assert_eq!(check_line(&far), Err(FreeWallError::BadCoordinate));
    let near = [MapPoint::new(0.0, 0.0), MapPoint::new(0.5, 0.0)];
    assert_eq!(check_line(&near), Err(FreeWallError::PointsTooClose));
    assert_eq!(check_line(&corner()), Ok(()));
}

#[test]
fn every_fault_reads_as_words() {
    for e in [
        FreeWallError::TooFewPoints(1),
        FreeWallError::TooManyPoints,
        FreeWallError::BadCoordinate,
        FreeWallError::PointsTooClose,
    ] {
        assert!(e.to_string().contains("point"), "{e}");
    }
    assert!(
        WallError::Free(FreeWallError::TooManyPoints)
            .to_string()
            .contains("64")
    );
}

#[test]
fn sections_run_the_line_with_no_repeated_corner() {
    let sections = wall(corner()).sections();
    // 10 m + 10 m at 1 m steps: 11 on the first segment, 10 more on the second.
    assert_eq!(sections.len(), 21);
    let last = sections.last().unwrap();
    // Texture distance runs along the near face, which the inside of a corner shortens.
    assert!((last.along_m - 20.0).abs() < 1.0, "{}", last.along_m);
    // The first section straddles the start across the line: north is -z, so the
    // far face (left of an eastward line) is north of the near face.
    let first = sections[0];
    assert!(first.far.z < first.near.z);
    assert!((first.near.x - first.far.x).abs() < 1e-9);
    let width = (first.far - first.near).length();
    assert!((width - WallKind::Concrete.thickness_m()).abs() < 1e-9);
}

#[test]
fn a_corner_section_is_turned_between_its_two_segments() {
    let sections = wall(corner()).sections();
    // The corner at (10, 0) is section 10: its faces lie on the diagonal.
    let corner = sections[10];
    let mid = (corner.near + corner.far) * 0.5;
    assert!((mid.x - 10.0).abs() < 1e-9 && mid.z.abs() < 1e-9);
    assert!((corner.far.x - corner.near.x).abs() > 1e-3);
    assert!((corner.far.z - corner.near.z).abs() > 1e-3);
}

#[test]
fn a_u_turn_keeps_its_own_direction() {
    let w = wall(vec![
        MapPoint::new(0.0, 0.0),
        MapPoint::new(5.0, 0.0),
        MapPoint::new(0.0, 0.0001),
    ]);
    // No panic and finite faces even where the two directions cancel.
    assert!(w.sections().iter().all(|s| s.near.x.is_finite()));
    assert!(w.normal_at(0, false, true).x.is_finite());
}

#[test]
fn walls_round_trip_through_json() {
    let w = wall(corner());
    let json = serde_json::to_string(&w).unwrap();
    assert!(json.contains("heightM"));
    assert_eq!(serde_json::from_str::<FreeWall>(&json).unwrap(), w);
}
