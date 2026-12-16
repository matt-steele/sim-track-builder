//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::ground::{BoundaryPoint, SurfaceKind};
use crate::pit::test_support::{STRAIGHT_M, crossing_lane, ids, stadium, stadium_spec};
use crate::scenery::DEFAULT_FROM_ROAD_M;
use crate::wall::WallKind;

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// The gap beyond the road edge of a tree at plan point `at`, from the stadium's
/// nearest road anywhere.
fn gap(at: (f64, f64)) -> f64 {
    let layout = stadium();
    let (s, offset) = layout.position_of(at.0, at.1, None);
    offset.abs() - layout.track_at(s).half_width
}

#[test]
fn no_bands_means_no_trees() {
    assert!(editor().band_trees().unwrap().is_empty());
}

#[test]
fn a_band_scatters_trees_clear_of_the_road_and_follows_the_layout() {
    let mut ed = editor();
    let id = ed
        .add_tree_band(Side::Right, (50.0, 350.0), DEFAULT_FROM_ROAD_M, 1_000)
        .unwrap();
    let bands = ed.band_trees().unwrap();
    assert_eq!(bands[0].id, id);
    assert!(bands[0].trees.len() > 50);
    assert!(
        bands[0]
            .trees
            .iter()
            .all(|t| gap(t.at) >= DEFAULT_FROM_ROAD_M - 1e-6)
    );
    // The same document gives the same trees.
    assert_eq!(ed.band_trees().unwrap(), bands);
    // Widening the road moves the trees with its edge.
    ed.set_all_widths(16.0, 2_000).unwrap();
    let wider = ed.band_trees().unwrap();
    assert_ne!(wider, bands);
}

#[test]
fn trees_keep_clear_of_walls_and_stand_behind_them() {
    let mut ed = editor();
    ed.add_wall(
        (WallKind::Concrete, Side::Right),
        (0.0, STRAIGHT_M),
        3.0,
        1_000,
    )
    .unwrap();
    let id = ed
        .add_tree_band(Side::Right, (50.0, 350.0), 0.0, 2_000)
        .unwrap();
    ed.set_tree_rule(&id, crate::editor::TreeRule::Depth, 15.0, 3_000)
        .unwrap();
    let trees = &ed.band_trees().unwrap()[0].trees;
    // Behind the wall trees may come closer than 12 m, never onto or in front of it.
    assert!(trees.iter().any(|t| gap(t.at) < 12.0));
    let far = 3.0 + WallKind::Concrete.thickness_m() + WALL_CLEAR_M;
    assert!(trees.iter().all(|t| gap(t.at) >= far - 1e-6));
}

#[test]
fn trees_keep_out_of_drivable_areas_and_the_pit_lane() {
    let mut ed = editor();
    // A band hugging the inside of the first straight, where the pit lane runs.
    let id = ed
        .add_tree_band(Side::Left, (20.0, 380.0), 0.0, 1_000)
        .unwrap();
    ed.set_tree_rule(&id, crate::editor::TreeRule::Clear, ROAD_CLEAR_M, 2_000)
        .unwrap();
    let before = ed.band_trees().unwrap()[0].trees.clone();
    let mut doc = ed.document().clone();
    doc.pit = Some(crossing_lane());
    ed.open(doc, 3_000).unwrap();
    let pit = ed.pit_scene().expect("the lane builds");
    let after = &ed.band_trees().unwrap()[0].trees;
    // The scatter fills the band elsewhere, so the trees move rather than thin out.
    assert_ne!(after, &before);
    for t in after {
        for f in pit.lane.frames() {
            let d = (t.at.0 - f.position.x).hypot(t.at.1 + f.position.z);
            assert!(d >= f.half_width_left.min(f.half_width_right) + ROAD_CLEAR_M - 0.5);
        }
    }
    // A drivable area over the band's stretch takes its ground too.
    let mut ed2 = editor();
    let id = ed2
        .add_tree_band(Side::Right, (50.0, 350.0), 0.0, 1_000)
        .unwrap();
    ed2.set_tree_rule(&id, crate::editor::TreeRule::Clear, ROAD_CLEAR_M, 2_000)
        .unwrap();
    let open = ed2.band_trees().unwrap()[0].trees.clone();
    let point = |fraction| BoundaryPoint {
        at: crate::layout::Station::new("e1", fraction),
        offset_m: 25.0,
        height_offset_m: 0.0,
    };
    let anchors = (
        crate::layout::Station::new("e1", 0.1),
        crate::layout::Station::new("e1", 0.9),
    );
    ed2.add_runoff_area(
        SurfaceKind::Gravel,
        Side::Right,
        anchors,
        vec![point(0.3), point(0.7)],
        3_000,
    )
    .unwrap();
    let covered = ed2.band_trees().unwrap()[0].trees.clone();
    assert_ne!(covered, open);
    // Round the area's middle, where it is 25 m deep, no tree stands within it.
    let layout = stadium();
    for t in &covered {
        let (s, _) = layout.position_of(t.at.0, t.at.1, None);
        if (150.0..250.0).contains(&s) {
            assert!(gap(t.at) >= 25.0 + ROAD_CLEAR_M - 0.5, "{}", gap(t.at));
        }
    }
}

#[test]
fn plan_turns_world_z_into_north() {
    assert_eq!(plan(crate::math::Vec3::new(1.0, 2.0, -3.0)), (1.0, 3.0));
}

#[test]
fn the_export_spec_carries_every_bands_trees() {
    let mut ed = editor();
    let spec = ed.with_trees(ExportSpec::new("t")).unwrap();
    assert!(spec.scene.trees.is_empty());
    ed.add_tree_band(Side::Right, (50.0, 350.0), DEFAULT_FROM_ROAD_M, 1_000)
        .unwrap();
    ed.add_tree_band(Side::Left, (500.0, 700.0), DEFAULT_FROM_ROAD_M, 2_000)
        .unwrap();
    let spec = ed.with_trees(ExportSpec::new("t")).unwrap();
    let total: usize = ed.band_trees().unwrap().iter().map(|b| b.trees.len()).sum();
    assert_eq!(spec.scene.trees.len(), total);
}

#[test]
fn the_track_wide_cap_holds_and_earlier_bands_keep_their_trees() {
    // Dense bands on both sides: a small budget runs out part way, the earlier bands
    // keep exactly the trees they have without a cap, and later bands get none.
    let mut ed = editor();
    for (i, side) in [Side::Right, Side::Left, Side::Right]
        .into_iter()
        .enumerate()
    {
        let from = 50.0 + 100.0 * i as f64;
        ed.add_tree_band(
            side,
            (from, from + 90.0),
            DEFAULT_FROM_ROAD_M,
            1_000 * (i as u64 + 1),
        )
        .unwrap();
    }
    let free = ed.band_trees().unwrap();
    let first = free[0].trees.len();
    assert!(first > 10 && free[1].trees.len() > 10);
    let budget = first + 5;
    let capped = ed.band_trees_within(budget).unwrap();
    assert_eq!(capped.len(), 3);
    assert_eq!(capped[0], free[0]);
    assert_eq!(capped[1].trees, free[1].trees[..5]);
    assert!(capped[2].trees.is_empty());
    let total: usize = capped.iter().map(|b| b.trees.len()).sum();
    assert_eq!(total, budget);
    const { assert!(MAX_TREES_PER_TRACK >= 5 * crate::scenery::MAX_TREES_PER_BAND) };
}
