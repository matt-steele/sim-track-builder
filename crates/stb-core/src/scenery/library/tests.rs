//! Tests of the model catalogue.

use super::*;

#[test]
fn ids_are_unique_and_found() {
    for (i, m) in MODELS.iter().enumerate() {
        assert_eq!(model(m.id), Some(m));
        assert!(MODELS[..i].iter().all(|o| o.id != m.id), "{} repeats", m.id);
    }
    assert_eq!(model("no_such_model"), None);
}

#[test]
fn models_of_lists_only_that_kind() {
    let boards = models_of(StructureKind::BrakingBoard);
    assert_eq!(boards.len(), 4);
    assert!(boards.iter().all(|m| m.kind == StructureKind::BrakingBoard));
    assert!(models_of(StructureKind::Wall).is_empty());
}

#[test]
fn swap_distances_are_positive() {
    assert!(MODELS.iter().all(|m| m.swap_distance_m > 0.0));
}

#[test]
fn row_builds_a_model() {
    let m = row("x", StructureKind::Cone, Snap::Road, 5.0);
    assert_eq!((m.id, m.snap, m.swap_distance_m), ("x", Snap::Road, 5.0));
}
