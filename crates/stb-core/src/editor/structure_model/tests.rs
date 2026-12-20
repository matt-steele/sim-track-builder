//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{ids, stadium_spec};
use crate::scenery::StructureKind;

/// A document holding the stadium.
fn doc() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

#[test]
fn a_matching_model_is_stored_and_snaps_to_its_surface() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Cone, 1.0, 2.0).unwrap();
    d.set_structure_model(&id, Some("cone")).unwrap();
    let s = &d.structures()[0];
    assert_eq!(s.model.as_deref(), Some("cone"));
    assert!(s.on_road, "a cone stands on the road");
    d.set_structure_model(&id, None).unwrap();
    assert_eq!(d.structures()[0].model, None);
}

#[test]
fn an_unknown_model_or_another_kinds_is_refused() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Wall, 0.0, 0.0).unwrap();
    assert!(d.set_structure_model(&id, Some("nope")).is_err());
    assert!(d.set_structure_model(&id, Some("cone")).is_err());
    assert!(d.set_structure_model("zz", Some("cone")).is_err());
    assert_eq!(d.structures()[0].model, None);
}

#[test]
fn the_editor_makes_it_one_undo_step() {
    let mut ed = Editor::default();
    ed.open(doc(), 0).unwrap();
    let id = ed
        .add_structure(StructureKind::Grandstand, (0.0, 0.0), 1_000)
        .unwrap();
    ed.set_structure_model(&id, Some("grandstand"), 2_000)
        .unwrap();
    assert!(ed.document().structures()[0].model.is_some());
    assert!(ed.undo());
    assert!(ed.document().structures()[0].model.is_none());
}
