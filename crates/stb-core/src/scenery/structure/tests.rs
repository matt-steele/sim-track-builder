//! Unit tests for the parent module.
use super::*;

/// A building at the origin with a 20 by 10 footprint.
fn building() -> Structure {
    let mut s = Structure::new("s1", StructureKind::Building, 0.0, 0.0);
    (s.width_m, s.depth_m) = (20.0, 10.0);
    s
}

#[test]
fn a_new_structure_has_the_kinds_default_size_and_checks() {
    for kind in StructureKind::ALL {
        let s = Structure::new("s1", kind, 5.0, -7.0);
        assert_eq!((s.x, s.z, s.rotation_deg), (5.0, -7.0, 0.0));
        assert_eq!(s.width_m, kind.default_size().width_m);
        assert!(s.check().is_ok());
    }
}

/// An edit to a structure and the field words its error names.
type Case = (fn(&mut Structure), &'static str);

#[test]
fn check_refuses_each_bad_number() {
    let cases: [Case; 8] = [
        (|s| s.x = f64::NAN, "x position"),
        (|s| s.x = 1.0e9, "x position"),
        (|s| s.z = -1.0e9, "z position"),
        (|s| s.rotation_deg = 400.0, "rotation"),
        (|s| s.width_m = 0.1, "width"),
        (|s| s.depth_m = 1_000.0, "depth"),
        (|s| s.height_m = 0.0, "height"),
        (|s| s.height_m = f64::INFINITY, "height"),
    ];
    for (edit, what) in cases {
        let mut s = building();
        edit(&mut s);
        let err = s.check().unwrap_err();
        assert_eq!(err, StructureError::OutOfRange(what));
        assert!(err.to_string().contains(what));
    }
}

#[test]
fn a_quarter_turn_swings_the_footprint_clockwise_on_the_map() {
    let mut s = building();
    // Unturned, the front runs east and the back is south (+z).
    let [fl, fr, br, _] = s.footprint();
    assert_eq!((fl, fr, br), ((-10.0, -5.0), (10.0, -5.0), (10.0, 5.0)));
    s.rotation_deg = 90.0;
    let (x, z) = s.to_world(10.0, 0.0);
    assert!(x.abs() < 1e-9 && (z - 10.0).abs() < 1e-9);
}

#[test]
fn the_base_sits_on_the_lowest_ground_less_the_sink() {
    let s = building();
    // Ground rises with x: the lowest spot is the west corners at x = -10.
    let slope = |x: f64, _: f64| Some(x / 10.0);
    assert_eq!(s.base_height(&slope), Some(-1.0 - STRUCTURE_SINK_M));
    // No ground anywhere gives no base.
    assert_eq!(s.base_height(&|_, _| None), None);
}

#[test]
fn structures_are_solid_by_default_and_old_saves_read_as_solid() {
    assert!(building().collides);
    let mut json = serde_json::to_value(building()).unwrap();
    json.as_object_mut().unwrap().remove("collides");
    let read: Structure = serde_json::from_value(json).unwrap();
    assert!(read.collides);
}
