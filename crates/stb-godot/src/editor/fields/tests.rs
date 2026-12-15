//! Unit tests for element fields.

use super::*;
use crate::editor::kinds::ElementKind;

#[test]
fn names_round_trip() {
    for field in Field::ALL {
        assert_eq!(Field::from_name(field.name()).unwrap(), field);
    }
    assert!(Field::from_name("colour").is_err());
}

#[test]
fn every_kind_lists_its_fields_with_values() {
    for kind in ElementKind::ALL {
        let e = kind.create(8.0);
        let views = views(&e);
        assert_eq!(views.len(), fields_of(&e).len());
        for v in views {
            assert!(v.min <= v.value && v.value <= v.max, "{v:?}");
            assert!(v.step > 0.0);
        }
    }
    assert_eq!(get(&ElementKind::Straight.create(8.0), Field::Apex), None);
}

#[test]
fn every_field_can_be_set_and_read_back() {
    for kind in ElementKind::ALL {
        let mut e = kind.create(8.0);
        for &field in fields_of(&e.clone()) {
            let (min, max, _) = field.limits(&e);
            for target in [max, min] {
                set(&mut e, field, target).unwrap();
                let (min_now, max_now, _) = field.limits(&e);
                let expected = target.clamp(min_now, max_now);
                assert!(
                    (get(&e, field).unwrap() - expected).abs() < 1e-9,
                    "{field:?}"
                );
            }
        }
    }
}

#[test]
fn values_are_clamped_and_checked() {
    let mut e = ElementKind::Corner.create(8.0);
    set(&mut e, Field::TurnDeg, 1000.0).unwrap();
    assert_eq!(get(&e, Field::TurnDeg), Some(MAX_TURN_DEG));
    assert!(set(&mut e, Field::TurnDeg, f64::NAN).is_err());
    assert!(set(&mut e, Field::Length, 10.0).is_err());
}

#[test]
fn lengths_can_return_to_auto() {
    for kind in ElementKind::ALL {
        let mut e = kind.create(8.0);
        assert!(length_is_auto(&e));
        if set(&mut e, Field::Length, 40.0).is_ok() {
            assert!(!length_is_auto(&e));
        }
        reset_length(&mut e);
        assert!(length_is_auto(&e));
    }
}
