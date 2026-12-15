//! Unit tests for element creation and type changes.

use super::*;

#[test]
fn kinds_map_to_and_from_ui_indexes() {
    for kind in ElementKind::ALL {
        assert_eq!(ElementKind::from_index(kind.index() as i64).unwrap(), kind);
        assert_eq!(ElementKind::of(&kind.create(8.0)), kind);
    }
    assert!(ElementKind::from_index(3).is_err());
    assert!(ElementKind::from_index(-1).is_err());
}

#[test]
fn new_elements_use_friendly_defaults() {
    let ElementSpec::Corner(c) = ElementKind::Corner.create(9.0) else {
        panic!("not a corner");
    };
    assert_eq!((c.width_m, c.turn_deg), (9.0, NEW_CORNER_TURN_DEG));
    let ElementSpec::Chicane(c) = ElementKind::Chicane.create(9.0) else {
        panic!("not a chicane");
    };
    assert_eq!(c.restriction, DEFAULT_RESTRICTION);
    assert_eq!(ElementKind::Straight.create(9.0).width_m(), 9.0);
}

#[test]
fn widths_can_be_set_on_any_kind() {
    for kind in ElementKind::ALL {
        let mut e = kind.create(8.0);
        set_width(&mut e, 12.0);
        assert_eq!(e.width_m(), 12.0);
    }
}

#[test]
fn changing_back_restores_old_settings_and_keeps_width() {
    let mut memory = KindMemory::default();
    let mut e = ElementKind::Corner.create(8.0);
    if let ElementSpec::Corner(c) = &mut e {
        c.turn_deg = 45.0;
    }
    switch_kind(&mut e, ElementKind::Straight, &mut memory);
    assert_eq!(ElementKind::of(&e), ElementKind::Straight);
    set_width(&mut e, 11.0);
    switch_kind(&mut e, ElementKind::Corner, &mut memory);
    let ElementSpec::Corner(c) = &e else {
        panic!("not a corner");
    };
    assert_eq!((c.turn_deg, c.width_m), (45.0, 11.0));
}
