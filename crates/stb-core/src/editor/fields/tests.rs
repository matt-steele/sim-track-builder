//! Unit tests for the field descriptions.

use super::*;
use crate::editor::document::Document;
use crate::editor::element::{ElementKind, new_element};
use crate::layout::MIN_INSIDE_EDGE_RADIUS_M;

/// The field names of a new element of `kind`.
fn names(kind: ElementKind) -> Vec<&'static str> {
    fields_of(&new_element(kind, 8.0))
        .iter()
        .map(|f| f.name)
        .collect()
}

#[test]
fn each_kind_lists_its_fields_in_editor_order() {
    assert_eq!(names(ElementKind::Straight), ["widthM", "lengthM"]);
    assert_eq!(
        names(ElementKind::Corner),
        [
            "direction",
            "apexType",
            "turnDeg",
            "radiusM",
            "radiusChange",
            "widthM",
            "widthChange"
        ]
    );
}

#[test]
fn values_match_the_element() {
    let corner = fields_of(&new_element(ElementKind::Corner, 9.0));
    assert_eq!(corner[0].value, "right");
    assert_eq!(corner[2].value, 120.0);
    assert_eq!(corner[5].value, 9.0);
    // An unset length reads as the length the element is built at.
    let straight = new_element(ElementKind::Straight, 8.0);
    assert_eq!(fields_of(&straight)[1].value, effective_length_m(&straight));
}

#[test]
fn every_field_and_choice_can_be_set_back() {
    // Each field's own value, and each choice option, is accepted by set_field.
    for kind in ElementKind::ALL {
        let mut doc = Document::default();
        doc.change_kind(0, kind).expect("kind");
        for field in fields_of(doc.element(0).expect("there")) {
            doc.set_field(0, field.name, field.value.clone())
                .expect(field.name);
            if let Control::Choice(options) = field.control {
                for (value, _) in options {
                    doc.set_field(0, field.name, Value::from(*value))
                        .expect(value);
                }
            }
        }
    }
}

#[test]
fn length_ranges_follow_the_element() {
    let straight = new_element(ElementKind::Straight, 8.0);
    let Control::Slider { min, max, .. } = fields_of(&straight)[1].control else {
        panic!("length is a slider");
    };
    assert_eq!((min, max), length_range_m(&straight));
}

#[test]
fn auto_length_is_reported() {
    assert!(length_is_auto(&new_element(ElementKind::Straight, 8.0)));
    assert!(length_is_auto(&new_element(ElementKind::Corner, 8.0)));
    let mut doc = Document::default();
    doc.set_field(0, LENGTH_FIELD, Value::from(30.0))
        .expect("set");
    assert!(!length_is_auto(doc.element(0).expect("there")));
}

#[test]
fn spectrum_sliders_run_to_one_with_no_unit() {
    let Control::Slider {
        min,
        max,
        unit,
        ends,
        ..
    } = spectrum(-1.0, ("a", "b"))
    else {
        panic!("a slider");
    };
    assert_eq!((min, max, unit, ends), (-1.0, 1.0, "", ("a", "b")));
}

#[test]
fn layout_fields_hold_width_and_rotation() {
    let mut doc = Document::default();
    doc.rotate_to(std::f64::consts::FRAC_PI_2, (0.0, 0.0));
    let fields = layout_fields(doc.track());
    assert_eq!(fields[0].name, ALL_WIDTHS_FIELD);
    assert_eq!(fields[0].value, 8.0);
    assert_eq!(fields[1].name, ROTATION_FIELD);
    assert!((fields[1].value.as_f64().expect("number") - 90.0).abs() < 1e-9);
    assert_eq!(layout_fields(&TrackSpec::default())[0].value, 0.0);
}

#[test]
fn only_lengths_and_radii_are_open_ended() {
    let straight = fields_of(&new_element(ElementKind::Straight, 8.0));
    assert!(!straight[0].open_ended() && straight[1].open_ended());
    // A corner's radius may be typed past the fast end (T-147); nothing else may.
    let corner = fields_of(&new_element(ElementKind::Corner, 8.0));
    for field in corner {
        assert_eq!(
            field.open_ended(),
            field.name == RADIUS_FIELD,
            "{}",
            field.name
        );
    }
}

#[test]
fn a_corner_radius_is_in_metres_between_its_tightest_and_fast_ends() {
    // A new corner is medium on 8 m track: 2.5 w + 5 = 25 m, from a one foot inside edge (4 + 0.3048 m) to 50 m.
    let corner = new_element(ElementKind::Corner, 8.0);
    let radius = fields_of(&corner)
        .into_iter()
        .find(|f| f.name == RADIUS_FIELD)
        .expect("a radius field");
    assert_eq!(radius.value, 25.0);
    assert_eq!(
        radius.control,
        Control::Slider {
            min: 4.0 + MIN_INSIDE_EDGE_RADIUS_M,
            max: 50.0,
            step: 0.05,
            unit: "m",
            ends: ("Hairpin", "Fast"),
        }
    );
}

#[test]
fn the_radius_range_follows_the_width() {
    let range = |width| {
        let fields = fields_of(&new_element(ElementKind::Corner, width));
        let Control::Slider { min, max, .. } = fields[3].control else {
            panic!("radius is a slider");
        };
        (min, max)
    };
    assert_eq!(range(8.0), (4.0 + MIN_INSIDE_EDGE_RADIUS_M, 50.0));
    assert_eq!(range(12.0), (6.0 + MIN_INSIDE_EDGE_RADIUS_M, 70.0));
}

#[test]
fn setting_the_radius_reads_back_as_typed() {
    let mut doc = Document::default();
    for metres in [5.0, 12.5, 25.0, 40.0, 50.0] {
        doc.set_field(1, RADIUS_FIELD, Value::from(metres))
            .expect("radius");
        let fields = fields_of(doc.element(1).expect("there"));
        assert!((fields[3].value.as_f64().expect("number") - metres).abs() < 1e-9);
    }
}

#[test]
fn only_lengths_use_a_log_scale() {
    let straight = fields_of(&new_element(ElementKind::Straight, 8.0));
    assert!(!straight[0].log_scale() && straight[1].log_scale());
    assert!(
        fields_of(&new_element(ElementKind::Corner, 8.0))
            .iter()
            .all(|f| !f.log_scale())
    );
}
