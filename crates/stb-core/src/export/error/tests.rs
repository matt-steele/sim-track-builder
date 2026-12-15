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
