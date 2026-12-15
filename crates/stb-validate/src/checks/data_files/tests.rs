use super::*;
use crate::testing::{Fixture, mentions};

#[test]
fn the_exported_oval_passes() {
    // Our own export writes every field.
    assert_eq!(Fixture::oval("oval").run(&DataFiles), Vec::<String>::new());
}

#[test]
fn any_broken_ini_is_an_error() {
    // Any .ini in the folder, not just the known ones.
    let fx = Fixture::oval("oval");
    fx.write("data/cameras.ini", "[CAMERA_0]\r\nnot an entry\r\n");
    let found = fx.errors(&DataFiles);
    assert!(mentions(&found, "error: data/cameras.ini: line 2"));
}

#[test]
fn ui_json_must_parse_and_carry_its_fields() {
    // Invalid JSON, a non-object, and missing or bad fields.
    let fx = Fixture::oval("oval");
    fx.write(UI_JSON, "{ \"name\": ");
    assert!(mentions(
        &fx.errors(&DataFiles),
        "error: ui/ui_track.json: EOF"
    ));
    fx.write(UI_JSON, "[1, 2]");
    assert!(mentions(&fx.errors(&DataFiles), "is not a JSON object"));
    fx.write(
        UI_JSON,
        r#"{"name": " ", "pitboxes": "2.5", "length": "abc"}"#,
    );
    let found = fx.run(&DataFiles);
    assert!(mentions(&found, "needs a non-empty \"name\""));
    assert!(mentions(&found, "\"pitboxes\" must be a whole number"));
    assert!(mentions(
        &found,
        "warning: ui/ui_track.json: \"length\" should be"
    ));
    assert!(mentions(&found, "\"width\" should be"));
}

#[test]
fn numbers_may_be_strings() {
    // Mugello writes "5245"; JSON numbers work too; anything else is not a number.
    assert_eq!(json_number(&Value::from("5245")), Some(5245.0));
    assert_eq!(json_number(&Value::from(14)), Some(14.0));
    assert_eq!(json_number(&Value::from(true)), None);
    assert_eq!(json_number(&Value::from("wide")), None);
}

#[test]
fn a_missing_ui_json_is_left_to_the_structure_check() {
    // Reported once, by the structure check.
    let fx = Fixture::oval("oval");
    fx.remove(UI_JSON);
    assert!(fx.run(&DataFiles).is_empty());
}

#[test]
fn map_ini_needs_usable_numbers() {
    // A missing section, then zero, missing and non-numeric values.
    let fx = Fixture::oval("oval");
    fx.write(MAP_INI, "[OTHER]\r\nX=1\r\n");
    assert!(mentions(
        &fx.errors(&DataFiles),
        "has no [PARAMETERS] section"
    ));
    fx.write(
        MAP_INI,
        "[PARAMETERS]\r\nWIDTH=0\r\nHEIGHT=10\r\nX_OFFSET=abc\r\nZ_OFFSET=1\r\n",
    );
    let found = fx.errors(&DataFiles);
    assert!(mentions(&found, "WIDTH must be a positive number"));
    assert!(mentions(&found, "SCALE_FACTOR must be a positive number"));
    assert!(mentions(&found, "X_OFFSET must be a number"));
    assert!(!mentions(&found, "HEIGHT"));
}
