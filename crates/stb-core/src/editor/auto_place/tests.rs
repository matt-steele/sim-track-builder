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

/// An editor on the stadium with a concrete wall on the left of the first straight.
fn walled_editor() -> Editor {
    use crate::layout::Station;
    use crate::wall::{Wall, WallKind};
    let wall = Wall::new(
        "w1",
        WallKind::Concrete,
        Side::Left,
        Station::new("e1", 0.1),
        Station::new("e1", 0.9),
    );
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    doc.set_walls(vec![wall]).unwrap();
    let mut ed = Editor::default();
    ed.open(doc, 0).unwrap();
    ed
}

#[test]
fn the_site_knows_how_far_out_a_wall_reaches_on_its_side_only() {
    let ed = walled_editor();
    let site = ed.placement_site().unwrap();
    let middle = ed.layout().element_starts[0] + 50.0;
    assert!(site.barrier_m(middle, Side::Left) > 0.0);
    assert!(site.barrier_m(middle, Side::Right).abs() < 1e-12);
    let past = ed.layout().length_m - 1.0;
    assert!(site.barrier_m(past, Side::Left).abs() < 1e-12);
    assert!(!site.blocked((1.0e6, 1.0e6), 0.0, false));
    assert!(!site.blocked((1.0e6, 1.0e6), 0.0, true));
}

#[test]
fn a_chosen_start_straight_is_the_main_straight_and_a_pit_lane_sets_the_pit_side() {
    let mut ed = editor();
    ed.set_start_element(Some(0), 1).unwrap();
    let (from, to) = ed.main_straight();
    assert!(to - from > 1.0, "{from} {to}");
    ed.add_pit_lane(0, 2).unwrap();
    let side = ed.document().pit_lane().unwrap().anchor.at.side;
    assert_eq!(ed.pit_side(), side);
}

#[test]
fn a_track_with_no_chosen_start_straight_gets_poles_on_the_start_element() {
    let ed = editor();
    let plan = ed.auto_place_plan(&[DecorCategory::Lighting], 0).unwrap();
    assert!(!plan.add.is_empty());
    assert!(plan.add.iter().all(|s| s.kind == StructureKind::LightPole));
}

#[test]
fn a_degenerate_layout_is_reported_as_an_edit_error() {
    let error = curve_error(crate::surface::CurveError::Empty);
    assert!(matches!(error, EditError::BadField(text) if !text.is_empty()));
}
