//! Unit tests for the export error.

use super::*;

#[test]
fn every_error_has_a_message() {
    let errors = [
        ExportError::from(SceneError::BadSlots("grid")),
        ExportError::from(DataError::BadNumber("x")),
        ExportError::from(std::io::Error::other("disk")),
        ExportError::from(CentrelineError::Empty),
        ExportError::from(CurveError::Duplicate),
        ExportError::BadSetting("texture size"),
        ExportError::Verify("nope".into()),
    ];
    for e in &errors {
        assert!(!e.to_string().is_empty());
    }
    assert!(errors[6].to_string().contains("nope"));
    assert!(errors[4].to_string().starts_with("elevation"));
}

#[test]
fn area_errors_name_the_area() {
    // An area's error says which one; a triangulation error says areas.
    let area = ExportError::Area("Gravel trap 1".to_owned(), AreaError::CrossesRoad);
    assert!(area.to_string().contains("\"Gravel trap 1\""));
    let ground = ExportError::from(GroundError(spade::InsertionError::NAN));
    assert!(ground.to_string().starts_with("areas"));
    let land = ExportError::from(LandError::NoSeams);
    assert!(land.to_string().starts_with("land"));
    let kerb = ExportError::from(crate::kerb::KerbError::Backwards("k1".to_owned()));
    assert!(kerb.to_string().starts_with("kerbs"));
}

#[test]
fn wall_errors_name_the_wall() {
    let wall = ExportError::Wall("w3".to_owned(), crate::wall::WallError::TooFarInside);
    assert!(wall.to_string().starts_with("wall w3: "));
}
