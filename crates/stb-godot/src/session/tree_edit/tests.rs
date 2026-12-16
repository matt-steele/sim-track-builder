//! Unit tests for the parent module.
use stb_core::scenery::{DEFAULT_FROM_ROAD_M, TreeSpecies};

use super::{TOO_CLOSE, end_named};
use crate::session::Session;
use crate::session::tests::stadium;
use crate::session::wall_edit::tests::road_point;

/// The stadium with one band added on the right of the first straight; its id.
fn with_band() -> (Session, String) {
    let mut s = stadium();
    let (from, to) = (road_point(&s, 40.0, -1.0), road_point(&s, 120.0, -1.0));
    let id = s.add_tree_band_between(from, to, false).unwrap();
    (s, id)
}

#[test]
fn a_band_goes_beside_the_road_where_it_is_clicked() {
    // On the road: the default gap, on the side clicked, along the clicked stretch.
    let (s, id) = with_band();
    let band = s.editor().document().tree_bands()[0].clone();
    assert_eq!(band.id, id);
    assert_eq!(band.side, stb_core::pit::Side::Right);
    assert_eq!(band.from_road_m, DEFAULT_FROM_ROAD_M);
    let length = s.tree_bands()[0].length_m;
    assert!((length - 80.0).abs() < 1.0, "{length}");
}

#[test]
fn shift_keeps_the_clicked_gap_and_close_clicks_are_refused() {
    let mut s = stadium();
    let half = s.editor().layout().track_at(10.0).half_width;
    let (from, to) = (
        road_point(&s, 40.0, half + 8.0),
        road_point(&s, 90.0, half + 8.0),
    );
    s.add_tree_band_between(from, to, true).unwrap();
    let gap = s.editor().document().tree_bands()[0].from_road_m;
    assert!((gap - 8.0).abs() < 1e-3, "{gap}");
    assert_eq!(
        s.add_tree_band_between(from, from, false),
        Err(TOO_CLOSE.to_owned())
    );
}

#[test]
fn handles_drag_the_ends_and_bad_handles_are_refused() {
    let (mut s, id) = with_band();
    let far = road_point(&s, 200.0, -1.0);
    s.move_tree_handle(&format!("{id}/end"), far).unwrap();
    assert!(s.tree_bands()[0].length_m > 150.0);
    let near = road_point(&s, 60.0, -1.0);
    s.move_tree_handle(&format!("{id}/start"), near).unwrap();
    assert!(s.tree_bands()[0].length_m < 145.0);
    assert!(s.move_tree_handle("t1", far).is_err());
    assert!(s.move_tree_handle(&format!("{id}/middle"), far).is_err());
    assert!(s.move_tree_handle("t9/end", far).is_err());
    assert_eq!(end_named("lava"), None);
}

#[test]
fn the_inspector_edits_change_the_band() {
    let (mut s, id) = with_band();
    s.set_tree_rule(&id, "depthM", 60.0).unwrap();
    s.set_tree_weight(&id, "shrub", 2.0).unwrap();
    s.set_tree_side(&id, "left").unwrap();
    s.set_tree_seed(&id, 42).unwrap();
    let band = s.editor().document().tree_bands()[0].clone();
    assert_eq!(band.depth_m, 60.0);
    assert_eq!(band.mix.weight(TreeSpecies::Shrub), 2.0);
    assert_eq!(band.side, stb_core::pit::Side::Left);
    assert_eq!(band.seed, 42);
    // Unknown names and bad values are refused.
    assert!(s.set_tree_rule(&id, "colour", 1.0).is_err());
    assert!(s.set_tree_rule(&id, "depthM", -1.0).is_err());
    assert!(s.set_tree_weight(&id, "palm", 1.0).is_err());
    assert!(s.set_tree_side(&id, "up").is_err());
    assert!(s.set_tree_seed(&id, -1).is_err());
    s.remove_tree_band(&id).unwrap();
    assert!(s.tree_bands().is_empty());
    assert!(s.remove_tree_band(&id).is_err());
}
