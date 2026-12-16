//! Unit tests for the parent module.
use super::*;

#[test]
fn the_default_ribs_are_valid_and_a_rumble_strip() {
    let ribs = Ribs::default();
    assert!(ribs.check().is_ok());
    assert!(ribs.spacing_m > ribs.width_m);
}

#[test]
fn check_refuses_numbers_out_of_range() {
    let cases: [fn(&mut Ribs); 7] = [
        |r| r.height_m = MIN_RIB_HEIGHT_M / 2.0,
        |r| r.height_m = MAX_RIB_HEIGHT_M * 2.0,
        |r| r.width_m = MIN_RIB_WIDTH_M / 2.0,
        |r| r.width_m = MAX_RIB_WIDTH_M * 2.0,
        |r| r.spacing_m = MAX_RIB_SPACING_M * 2.0,
        // Ribs touching or overlapping: no low band between them.
        |r| r.spacing_m = r.width_m,
        |r| r.height_m = f64::NAN,
    ];
    for change in cases {
        let mut bad = Ribs::default();
        change(&mut bad);
        assert!(bad.check().is_err(), "{bad:?}");
    }
}

#[test]
fn ribs_save_in_camel_case() {
    let json = serde_json::to_value(Ribs::default()).unwrap();
    assert_eq!(json["heightM"], 0.02);
    assert_eq!(json["spacingM"], 0.4);
    assert_eq!(
        serde_json::from_value::<Ribs>(json).unwrap(),
        Ribs::default()
    );
}
