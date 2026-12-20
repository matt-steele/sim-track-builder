//! Tests of the preview's level of detail for library models.
use super::tests::session_with;
use super::*;

#[test]
fn a_library_model_draws_one_outline_box_at_far_detail() {
    use stb_core::scenery::GRANDSTAND_TIERS;
    use stb_core::scenery::StructureKind;
    let mut stand = Structure::new("s1", StructureKind::Grandstand, 100.0, 30.0);
    let plain = Structure::new("s2", StructureKind::Grandstand, 50.0, 30.0);
    stand.model = Some("grandstand".into());
    let mut s = session_with(vec![stand, plain]);
    // Up close both draw their tiers.
    assert_eq!(s.wall_arrays().len(), 2 * GRANDSTAND_TIERS);
    // Far away the model is one box; the item with no model keeps its tiers.
    s.set_structure_lod(Lod::Low);
    assert_eq!(s.wall_arrays().len(), 1 + GRANDSTAND_TIERS);
}
