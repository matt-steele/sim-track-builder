//! Unit tests for the parent module.
use super::*;

#[test]
fn categories_and_their_kinds_list_in_step() {
    let names = Session::decor_category_names();
    assert_eq!(names.len(), Session::decor_category_labels().len());
    assert_eq!(names[0], "structures");
    assert_eq!(
        Session::decor_kind_names("structures"),
        ["grandstand", "building", "gantry", "wall"]
    );
    assert_eq!(
        Session::decor_kind_names("signs").len(),
        Session::decor_kind_labels("signs").len()
    );
    // Custom has its one kind, which places the person's own meshes; an unknown name has none.
    assert_eq!(Session::decor_kind_names("custom"), ["custom"]);
    assert!(Session::decor_kind_labels("castles").is_empty());
}

#[test]
fn a_sign_face_is_typed_and_a_bad_one_is_refused() {
    let mut session = Session::default();
    let id = session
        .add_structure_at("brakingBoard", [0.0, 0.0])
        .unwrap();
    session
        .set_structure_face(&id, "50", "#ffffff", "#000000")
        .unwrap();
    let view = &session.structures()[0];
    assert_eq!(view.category, "signs");
    assert_eq!(
        view.face,
        Some(["50".into(), "#ffffff".into(), "#000000".into()])
    );
    assert!(
        session
            .set_structure_face(&id, "5~", "#ffffff", "#000000")
            .is_err()
    );
    assert!(
        session
            .set_structure_face("nope", "5", "#fff", "#000")
            .is_err()
    );
    // A tower has no face to edit.
    let stand = session.add_structure_at("grandstand", [50.0, 0.0]).unwrap();
    assert!(session.structures()[1].face.is_none());
    assert!(
        session
            .set_structure_face(&stand, "5", "#ffffff", "#000000")
            .is_err()
    );
}

#[test]
fn locking_marks_the_view_and_a_move_makes_it_hand_placed() {
    let mut session = Session::default();
    let id = session.add_structure_at("cone", [0.0, 0.0]).unwrap();
    session.set_structure_locked(&id, true).unwrap();
    assert!(session.structures()[0].locked);
    assert_eq!(session.structures()[0].origin, "hand");
    assert!(session.set_structure_locked("nope", true).is_err());
}

#[test]
fn sign_text_limits_and_strokes_follow_the_core() {
    assert!(Session::sign_text_ok("100 M"));
    assert!(!Session::sign_text_ok("100~"));
    assert!(!Session::sign_text_ok(
        &"1".repeat(Session::sign_max_chars() + 1)
    ));
    let strokes = Session::sign_strokes("11");
    assert_eq!(strokes.lines.len(), 2);
    assert!(strokes.width > 1.0);
    assert!(Session::sign_strokes("").lines.is_empty());
}
