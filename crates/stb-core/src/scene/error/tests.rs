//! Unit tests for the parent module.
use super::*;

#[test]
fn a_bad_grid_says_which_field() {
    // The grid's own message comes through unchanged.
    let err = SceneError::BadGrid(GridError::BadCount("columns", 4));
    assert_eq!(err.to_string(), "columns cannot be 4");
    assert_eq!(
        SceneError::BadSlots("grid slots").to_string(),
        format!("grid slots must be between 1 and {MAX_SLOTS}")
    );
}

#[test]
fn point_to_point_errors_say_what_to_do() {
    assert!(
        SceneError::OpenTooShort(250.0)
            .to_string()
            .contains("250 m")
    );
    assert!(
        SceneError::OpenMismatch
            .to_string()
            .contains("point-to-point")
    );
}
