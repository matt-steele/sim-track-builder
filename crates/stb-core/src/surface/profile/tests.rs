//! Unit tests for the parent module.
use super::*;

/// Tolerance for exact-arithmetic results.
const EPS: f64 = 1e-12;

/// Points from `(u, h)` pairs.
fn pts(pairs: &[(f64, f64)]) -> Vec<ProfilePoint> {
    pairs.iter().map(|&(u, h)| ProfilePoint { u, h }).collect()
}

#[test]
fn pivots_sit_at_the_centre_or_an_edge() {
    // Centre by default (approved choice 2).
    assert_eq!(Pivot::default(), Pivot::Centre);
    assert_eq!(Pivot::Centre.u(), 0.0);
    assert_eq!(Pivot::LeftEdge.u(), -1.0);
    assert_eq!(Pivot::RightEdge.u(), 1.0);
    assert_eq!(serde_json::to_value(Pivot::LeftEdge).unwrap(), "leftEdge");
}

#[test]
fn presets_have_ids_labels_and_valid_points() {
    // Every preset round-trips by id and builds.
    for preset in ProfilePreset::ALL {
        assert_eq!(ProfilePreset::from_id(preset.id()), Some(preset));
        assert!(!preset.label().is_empty());
        assert_eq!(check_points(&preset.points()), Ok(()));
    }
    assert_eq!(ProfilePreset::from_id("banana"), None);
    // The camber presets fall the way they are named.
    let left = ProfileCurve::new(&ProfilePreset::CamberLeft.points(), Pivot::Centre).unwrap();
    assert!(left.height(-1.0) < 0.0 && left.height(1.0) > 0.0);
    let right = ProfileCurve::new(&ProfilePreset::CamberRight.points(), Pivot::Centre).unwrap();
    assert!(right.height(-1.0) > 0.0 && right.height(1.0) < 0.0);
}

#[test]
fn a_crown_drops_its_edges_and_a_camber_is_straight() {
    // Crowned: 2% down at each edge, level on top.
    let crown = ProfileCurve::new(&ProfilePreset::Crowned.points(), Pivot::Centre).unwrap();
    assert!((crown.height(-1.0) + 0.02).abs() < EPS);
    assert!((crown.height(1.0) + 0.02).abs() < EPS);
    assert!(crown.height(0.0).abs() < EPS);
    // A two-point camber is a straight line across.
    let camber = ProfileCurve::new(&ProfilePreset::CamberRight.points(), Pivot::Centre).unwrap();
    assert!((camber.height(0.5) + 0.02).abs() < EPS);
}

#[test]
fn the_pivot_sits_on_the_baseline() {
    // Pivoting on the left edge lifts the right edge by the full fall.
    let camber = ProfilePreset::CamberRight.points();
    let left = ProfileCurve::new(&camber, Pivot::LeftEdge).unwrap();
    assert!(left.height(-1.0).abs() < EPS);
    assert!((left.height(1.0) + 0.08).abs() < EPS);
    let right = ProfileCurve::new(&camber, Pivot::RightEdge).unwrap();
    assert!(right.height(1.0).abs() < EPS);
    assert!((right.height(-1.0) - 0.08).abs() < EPS);
    // Unpinned heights are the points' own.
    assert!((right.unpinned(-1.0) - 0.04).abs() < EPS);
}

#[test]
fn columns_sample_the_curve() {
    // Each column holds the curve's height at that column.
    let crown = ProfileCurve::new(&ProfilePreset::Crowned.points(), Pivot::Centre).unwrap();
    let columns = crown.columns();
    for (j, h) in columns.columns().iter().enumerate() {
        assert!((h - crown.height(column_u(j))).abs() < EPS);
    }
}

#[test]
fn refuses_unusable_points() {
    // Each rule in turn.
    assert_eq!(check_points(&[]), Err(ProfileError::TooFewPoints));
    assert_eq!(
        check_points(&pts(&[(-1.0, 0.0)])),
        Err(ProfileError::TooFewPoints)
    );
    assert_eq!(
        check_points(&pts(&[(-0.9, 0.0), (1.0, 0.0)])),
        Err(ProfileError::EdgesMissing)
    );
    assert_eq!(
        check_points(&pts(&[(-1.0, 0.0), (0.5, 0.0), (0.52, 0.0), (1.0, 0.0)])),
        Err(ProfileError::TooClose)
    );
    assert_eq!(
        check_points(&pts(&[(-1.0, 0.0), (0.5, 0.0), (0.2, 0.0), (1.0, 0.0)])),
        Err(ProfileError::TooClose)
    );
    assert_eq!(
        check_points(&pts(&[(-1.0, 0.2), (1.0, 0.0)])),
        Err(ProfileError::BadHeight)
    );
    assert_eq!(
        ProfileCurve::new(&pts(&[(-1.0, f64::NAN), (1.0, 0.0)]), Pivot::Centre),
        Err(ProfileError::BadHeight)
    );
}

#[test]
fn errors_read_as_sentences() {
    // Every error has a message; the height limit is quoted from the constant.
    for e in [
        ProfileError::TooFewPoints,
        ProfileError::EdgesMissing,
        ProfileError::TooClose,
        ProfileError::BadHeight,
    ] {
        assert!(!e.to_string().is_empty());
    }
    assert!(ProfileError::BadHeight.to_string().contains("12%"));
}

#[test]
fn a_camber_falls_to_the_other_side_driving_the_other_way() {
    assert_eq!(
        ProfilePreset::CamberLeft.mirrored(),
        ProfilePreset::CamberRight
    );
    assert_eq!(
        ProfilePreset::CamberRight.mirrored(),
        ProfilePreset::CamberLeft
    );
    assert_eq!(ProfilePreset::Flat.mirrored(), ProfilePreset::Flat);
    assert_eq!(ProfilePreset::Crowned.mirrored(), ProfilePreset::Crowned);
}
