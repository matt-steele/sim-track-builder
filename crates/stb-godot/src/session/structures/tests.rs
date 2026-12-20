//! Unit tests for the parent module.
use super::*;

#[test]
fn structures_are_added_listed_picked_and_edited() {
    let mut session = Session::default();
    let first = session
        .add_structure_at("grandstand", [100.0, 50.0])
        .unwrap();
    let second = session.add_structure_at("building", [300.0, 50.0]).unwrap();
    let views = session.structures();
    assert_eq!(views.len(), 2);
    assert_eq!(
        (views[0].id.as_str(), views[0].number, views[0].kind),
        (first.as_str(), 1, "grandstand")
    );
    assert_eq!(views[0].at, [100.0, 50.0]);
    // The footprint corners go round the 60 by 12 m grandstand.
    assert_eq!(views[0].corners[0], [70.0, 44.0]);
    assert_eq!(views[0].corners[2], [130.0, 56.0]);
    // Picking: inside the footprint, then only by margin, then the nearer centre wins.
    assert_eq!(
        session.structure_at([100.0, 50.0], 0.0),
        Some(first.clone())
    );
    assert_eq!(session.structure_at([131.0, 50.0], 0.0), None);
    assert_eq!(
        session.structure_at([131.0, 50.0], 2.0),
        Some(first.clone())
    );
    assert_eq!(session.structure_at([200.0, 50.0], 0.0), None);
    session.move_structure(&second, [110.0, 50.0]).unwrap();
    assert_eq!(
        session.structure_at([105.0, 50.0], 0.0),
        Some(first.clone())
    );
    assert_eq!(
        session.structure_at([109.0, 50.0], 0.0),
        Some(second.clone())
    );
    // Numbers and kind.
    session
        .set_structure_number(&first, "heightM", 15.0)
        .unwrap();
    session
        .set_structure_number(&first, "rotationDeg", 90.0)
        .unwrap();
    session.set_structure_kind(&first, "wall").unwrap();
    assert!(session.structures()[0].collides);
    session.set_structure_collides(&first, false).unwrap();
    assert!(!session.structures()[0].collides);
    assert!(session.set_structure_collides("nope", true).is_err());
    assert!(!session.structures()[0].on_road);
    session.set_structure_on_road(&first, true).unwrap();
    assert!(session.structures()[0].on_road);
    assert!(session.set_structure_on_road("nope", true).is_err());
    let edited = &session.structures()[0];
    assert_eq!(
        (edited.height_m, edited.rotation_deg, edited.kind),
        (15.0, 90.0, "wall")
    );
    session.remove_structure(&second).unwrap();
    assert_eq!(session.structures().len(), 1);
}

#[test]
fn a_library_model_is_picked_by_id_and_shown_in_the_view() {
    let mut session = Session::default();
    let id = session.add_structure_at("cone", [0.0, 0.0]).unwrap();
    assert_eq!(session.structures()[0].model, None);
    session.set_structure_model(&id, Some("cone")).unwrap();
    let view = &session.structures()[0];
    assert_eq!(view.model.as_deref(), Some("cone"));
    assert!(view.on_road, "the model snaps it to its surface");
    assert!(
        session
            .set_structure_model(&id, Some("grandstand"))
            .is_err()
    );
    assert!(session.set_structure_model("nope", None).is_err());
    session.set_structure_model(&id, None).unwrap();
    assert_eq!(session.structures()[0].model, None);
}

#[test]
fn a_turned_structure_is_picked_where_it_stands() {
    let mut session = Session::default();
    let id = session.add_structure_at("wall", [0.0, 0.0]).unwrap();
    // A 30 by 0.6 m wall turned a quarter lies along the map's z axis.
    session
        .set_structure_number(&id, "rotationDeg", 90.0)
        .unwrap();
    assert_eq!(session.structure_at([0.0, 12.0], 0.0), Some(id.clone()));
    assert_eq!(session.structure_at([12.0, 0.0], 0.0), None);
}

#[test]
fn refused_edits_say_why_and_change_nothing() {
    let mut session = Session::default();
    assert!(
        session
            .add_structure_at("castle", [0.0, 0.0])
            .unwrap_err()
            .contains("castle")
    );
    assert!(session.add_structure_at("wall", [f64::NAN, 0.0]).is_err());
    let id = session.add_structure_at("wall", [0.0, 0.0]).unwrap();
    assert!(session.set_structure_number(&id, "widthM", 0.0).is_err());
    assert!(
        session
            .set_structure_number(&id, "colour", 1.0)
            .unwrap_err()
            .contains("colour")
    );
    assert!(session.set_structure_kind(&id, "castle").is_err());
    assert!(session.set_structure_kind("nope", "wall").is_err());
    assert!(session.move_structure("nope", [0.0, 0.0]).is_err());
    assert!(session.remove_structure("nope").is_err());
    assert_eq!(session.structures().len(), 1);
}

#[test]
fn the_choosers_and_ranges_come_from_the_core() {
    let names = Session::structure_kind_names();
    assert_eq!(names.len(), StructureKind::ALL.len());
    assert_eq!(names[..4], ["grandstand", "building", "gantry", "wall"]);
    assert_eq!(Session::structure_kind_labels().len(), names.len());
    assert_eq!(Session::structure_field_names().len(), 4);
    assert_eq!(
        Session::structure_field_range("rotationDeg"),
        Some((0.0, 360.0))
    );
    assert!(Session::structure_field_range("colour").is_none());
}
