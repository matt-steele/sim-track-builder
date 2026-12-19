//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::pit::test_support::{ids, stadium_spec};
use crate::scenery::{DecorOrigin, StructureKind};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// Every category Auto-place makes items for.
const ALL: [DecorCategory; 4] = [
    DecorCategory::Structures,
    DecorCategory::Signs,
    DecorCategory::Marshals,
    DecorCategory::Lighting,
];

#[test]
fn a_plan_changes_nothing_until_it_is_applied() {
    let mut ed = editor();
    let plan = ed.auto_place_plan(&ALL, 0).unwrap();
    assert!(!plan.add.is_empty());
    assert!(ed.document().structures().is_empty());
    ed.apply_auto_place(&plan, 1).unwrap();
    assert_eq!(ed.document().structures().len(), plan.add.len());
    assert!(
        ed.document()
            .structures()
            .iter()
            .all(|s| s.origin == DecorOrigin::Auto && !s.id.is_empty())
    );
}

#[test]
fn applying_is_one_undo_step() {
    let mut ed = editor();
    let plan = ed.auto_place_plan(&ALL, 0).unwrap();
    ed.apply_auto_place(&plan, 1).unwrap();
    assert!(ed.undo());
    assert!(ed.document().structures().is_empty());
}

#[test]
fn running_again_replaces_untouched_items_and_keeps_a_moved_one() {
    let mut ed = editor();
    let first = ed.auto_place_plan(&ALL, 0).unwrap();
    ed.apply_auto_place(&first, 1).unwrap();
    let total = ed.document().structures().len();
    let moved = ed.document().structures()[0].id.clone();
    ed.move_structure(&moved, (1_234.0, 1_234.0), 2).unwrap();
    let second = ed.auto_place_plan(&ALL, 0).unwrap();
    assert_eq!(second.replace.len(), total - 1);
    assert!(!second.replace.contains(&moved));
    ed.apply_auto_place(&second, 3).unwrap();
    assert!(ed.document().structures().iter().any(|s| s.id == moved));
}

#[test]
fn nothing_is_placed_on_the_road_or_inside_a_wall_of_it() {
    let mut ed = editor();
    let plan = ed.auto_place_plan(&ALL, 0).unwrap();
    ed.apply_auto_place(&plan, 1).unwrap();
    let layout = ed.layout();
    for item in ed.document().structures() {
        if item.kind == StructureKind::Gantry {
            continue;
        }
        let (s, offset) = layout.position_of(item.x, -item.z, None);
        let half = layout.track_at(s).half_width;
        assert!(offset.abs() > half, "{:?} stands on the road", item.kind);
    }
}

#[test]
fn trees_keep_clear_of_decor_footprints() {
    let mut ed = editor();
    let id = ed
        .add_structure(StructureKind::Building, (0.0, -300.0), 1)
        .unwrap();
    let kerbs = ed.fitting_kerb_bands();
    let keepout = ed.tree_keepout(&kerbs).unwrap();
    assert!(keepout.blocks((0.0, 300.0), 0.0, 0.0), "{id}");
    assert!(
        !ed.ground_keepout(&kerbs, true)
            .unwrap()
            .blocks((0.0, 300.0), 0.0, 0.0)
    );
}

#[test]
fn passing_the_structure_limit_is_refused() {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    for _ in 0..MAX_STRUCTURES {
        doc.add_structure(StructureKind::Cone, 0.0, 0.0).unwrap();
    }
    let plan = AutoPlacePlan {
        replace: Vec::new(),
        add: vec![crate::scenery::Structure::new(
            "",
            StructureKind::Cone,
            1.0,
            1.0,
        )],
        kept: 0,
        skipped: std::collections::BTreeMap::new(),
    };
    assert!(doc.apply_auto_place(&plan).is_err());
}

#[test]
fn the_pit_side_defaults_to_the_right_and_the_main_straight_to_the_start_line() {
    let ed = editor();
    assert_eq!(ed.pit_side(), Side::Right);
    let (from, to) = ed.main_straight();
    assert!(to >= from);
}
