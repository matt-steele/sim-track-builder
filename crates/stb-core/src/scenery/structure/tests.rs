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
        // A custom item is whole only once it names its mesh.
        assert_eq!(s.check().is_ok(), kind != StructureKind::Custom);
    }
}

#[test]
fn only_a_custom_item_has_a_mesh_and_it_must() {
    let mut custom = Structure::new("s1", StructureKind::Custom, 0.0, 0.0);
    assert!(matches!(custom.check(), Err(StructureError::BadAsset(_))));
    custom.asset = Some("a1".into());
    assert_eq!(custom.check(), Ok(()));
    custom.asset = Some(String::new());
    assert!(custom.check().is_err());
    let mut cone = Structure::new("s2", StructureKind::Cone, 0.0, 0.0);
    cone.asset = Some("a1".into());
    let error = cone.check().unwrap_err();
    assert!(error.to_string().contains("custom item"));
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
        (|s| s.width_m = 0.05, "width"),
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
    let slope = |x: f64, _: f64| vec![x / 10.0];
    assert_eq!(s.base_height(&slope), Some(-1.0 - STRUCTURE_SINK_M));
    // No ground anywhere gives no base.
    assert_eq!(s.base_height(&|_, _| Vec::new()), None);
}

#[test]
fn a_structure_on_the_road_stands_on_the_deck_not_the_road_under_it() {
    // A deck 6 m up over a road at 0 m, so two layers at every spot.
    let layers = |_: f64, _: f64| vec![0.0, 6.0];
    let mut s = building();
    assert_eq!(s.base_height(&layers), Some(-STRUCTURE_SINK_M));
    s.on_road = true;
    assert_eq!(s.base_height(&layers), Some(6.0 - STRUCTURE_SINK_M));
}

#[test]
fn a_structure_on_the_road_takes_the_lowest_of_its_spots_and_skips_bare_ones() {
    let mut s = building();
    s.on_road = true;
    // Road only east of the centre, rising with x: the east corners (x = 10) are
    // the only spots with a surface, and the centre sits on its edge.
    let east_only = |x: f64, _: f64| if x >= 0.0 { vec![x] } else { Vec::new() };
    assert_eq!(s.base_height(&east_only), Some(0.0 - STRUCTURE_SINK_M));
    assert_eq!(s.base_height(&|_, _| Vec::new()), None);
}

#[test]
fn old_saves_read_as_standing_on_the_ground() {
    let mut json = serde_json::to_value(building()).unwrap();
    assert_eq!(json["onRoad"], false);
    json.as_object_mut().unwrap().remove("onRoad");
    let read: Structure = serde_json::from_value(json).unwrap();
    assert!(!read.on_road);
}

#[test]
fn structures_are_solid_by_default_and_old_saves_read_as_solid() {
    assert!(building().collides);
    let mut json = serde_json::to_value(building()).unwrap();
    json.as_object_mut().unwrap().remove("collides");
    let read: Structure = serde_json::from_value(json).unwrap();
    assert!(read.collides);
}

#[test]
fn only_signs_hold_a_face_and_it_must_check() {
    let mut cone = Structure::new("s1", StructureKind::Cone, 0.0, 0.0);
    assert!(cone.face.is_none() && cone.check().is_ok());
    cone.face = SignFace::default_for(StructureKind::BrakingBoard);
    assert!(matches!(cone.check(), Err(StructureError::BadFace(_))));
    let mut board = Structure::new("s2", StructureKind::BrakingBoard, 0.0, 0.0);
    assert!(board.check().is_ok());
    board.face.as_mut().unwrap().text = "~".into();
    let err = board.check().unwrap_err();
    assert!(err.to_string().contains("sign text"));
}

#[test]
fn the_new_fields_stay_out_of_a_save_until_used() {
    let s = building();
    let json = serde_json::to_value(&s).unwrap();
    for field in ["origin", "locked", "face"] {
        assert!(json.get(field).is_none(), "{field}");
    }
    let mut s = s;
    s.origin = DecorOrigin::Auto;
    s.locked = true;
    let json = serde_json::to_value(&s).unwrap();
    assert_eq!(json["origin"], "auto");
    assert_eq!(json["locked"], true);
}

#[test]
fn a_model_must_exist_and_suit_the_kind() {
    let mut s = Structure::new("s1", StructureKind::Grandstand, 0.0, 0.0);
    s.model = Some("grandstand".into());
    assert_eq!(s.check(), Ok(()));
    s.model = Some("cone".into());
    assert!(matches!(s.check(), Err(StructureError::BadModel(_))));
    s.model = Some("nope".into());
    assert!(s.check().is_err());
    assert!(s.check().unwrap_err().to_string().contains("model"));
}

#[test]
fn a_file_without_a_model_reads_as_none_and_a_model_round_trips() {
    let s = Structure::new("s1", StructureKind::Gantry, 0.0, 0.0);
    let text = serde_json::to_string(&s).unwrap();
    assert!(!text.contains("model"));
    let mut with = s.clone();
    with.model = Some("start_gantry".into());
    let back: Structure = serde_json::from_str(&serde_json::to_string(&with).unwrap()).unwrap();
    assert_eq!(back, with);
    assert_eq!(
        serde_json::from_str::<Structure>(&text).unwrap().model,
        None
    );
}
