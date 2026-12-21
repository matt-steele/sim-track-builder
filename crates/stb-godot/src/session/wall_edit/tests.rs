//! Unit tests for the parent module.
use stb_core::editor::WallEnd;
use stb_core::wall::{DEFAULT_OFFSET_M, WallKind};

use super::{ADD_REACH_M, DRAG_REACH_M};

use crate::session::tests::stadium;

/// The stadium's road half width, metres (the default width).
fn half_width(s: &crate::session::Session) -> f64 {
    s.editor().layout().track_at(10.0).half_width
}

/// The map position `lateral` metres left of the centreline, `s` metres along the lap.
pub(crate) fn road_point(s: &crate::session::Session, at_s: f64, lateral: f64) -> [f64; 2] {
    let pose = s.editor().layout().track_at(at_s).pose;
    let (x, y) = stb_core::layout::offset_point(&pose, lateral);
    [x, -y]
}

#[test]
fn a_wall_goes_where_it_is_clicked() {
    let mut s = stadium();
    // 4 m beyond the left (north) edge of the first straight.
    let gap = half_width(&s) + 4.0;
    let (from, to) = (road_point(&s, 40.0, gap), road_point(&s, 90.0, gap));
    let id = s.add_wall_between("armco", from, to, true).unwrap();
    let w = s.editor().document().walls()[0].clone();
    assert_eq!(w.id, id);
    assert_eq!(w.kind, WallKind::Armco);
    assert!((w.offset_m - 4.0).abs() < 1e-3, "{}", w.offset_m);
    // Clicks on the road give the default gap, on the right (south) side.
    let (from, to) = (road_point(&s, 40.0, -1.0), road_point(&s, 90.0, -1.0));
    let id = s.add_wall_between("concrete", from, to, false).unwrap();
    let w = s.editor().document().walls()[1].clone();
    assert_eq!((w.id, w.offset_m), (id, DEFAULT_OFFSET_M));
    assert_eq!(w.side, stb_core::pit::Side::Right);
}

#[test]
fn a_click_off_the_road_snaps_to_the_default_gap_unless_free() {
    let mut s = stadium();
    // Clicks 10.9 m beyond the left edge: snapped to the default gap, kept when free.
    let gap = half_width(&s) + 10.9;
    let (from, to) = (road_point(&s, 40.0, gap), road_point(&s, 90.0, gap));
    s.add_wall_between("armco", from, to, false).unwrap();
    s.add_wall_between("armco", from, to, true).unwrap();
    let walls = s.editor().document().walls().to_vec();
    assert_eq!(walls[0].offset_m, DEFAULT_OFFSET_M);
    assert!(
        (walls[1].offset_m - 10.9).abs() < 1e-3,
        "{}",
        walls[1].offset_m
    );
}

#[test]
fn clicks_against_the_driving_direction_take_the_short_way() {
    let mut s = stadium();
    let (late, early) = (road_point(&s, 150.0, -1.0), road_point(&s, 50.0, -1.0));
    s.add_wall_between("concrete", late, early, false).unwrap();
    let view = &s.walls()[0];
    assert!((view.length_m - 100.0).abs() < 1.0, "{}", view.length_m);
    // Over the start line: from 20 m after it back to 20 m before it.
    let lap = s.editor().layout().length_m;
    let (after, before) = (road_point(&s, 20.0, -1.0), road_point(&s, lap - 20.0, -1.0));
    s.add_wall_between("concrete", after, before, false)
        .unwrap();
    assert!(s.walls()[1].length_m < 100.0, "{}", s.walls()[1].length_m);
}

#[test]
fn every_edit_changes_the_wall_and_bad_ones_say_why() {
    let mut s = stadium();
    let (from, to) = (road_point(&s, 50.0, -1.0), road_point(&s, 150.0, -1.0));
    let id = s.add_wall_between("concrete", from, to, false).unwrap();
    s.set_wall_kind(&id, "catchFence").unwrap();
    s.set_wall_side(&id, "left").unwrap();
    s.set_wall_height(&id, 5.0).unwrap();
    s.set_wall_offset(&id, 8.0).unwrap();
    s.move_wall_handle(&format!("{id}/end"), road_point(&s, 200.0, 0.0))
        .unwrap();
    let view = s.walls()[0].clone();
    assert_eq!((view.kind, view.side), ("catchFence", "left"));
    assert_eq!((view.height_m, view.offset_m), (5.0, 8.0));
    assert!((view.length_m - 150.0).abs() < 1.0, "{}", view.length_m);
    // Refusals come back as words.
    assert!(s.set_wall_kind(&id, "hedge").is_err());
    assert!(s.set_wall_side(&id, "up").is_err());
    assert!(s.set_wall_height(&id, 99.0).is_err());
    assert!(s.set_wall_offset(&id, -1.0).is_err());
    assert!(s.move_wall_handle("w1", [0.0, 0.0]).is_err());
    assert!(s.move_wall_handle("w1/middle", [0.0, 0.0]).is_err());
    assert!(
        s.add_wall_between("hedge", [0.0, 0.0], [5.0, 0.0], false)
            .is_err()
    );
    let here = road_point(&s, 400.0, 0.0);
    assert!(
        s.add_wall_between("armco", here, here, false)
            .unwrap_err()
            .contains("further")
    );
    s.remove_wall(&id).unwrap();
    assert!(s.walls().is_empty());
    assert!(s.remove_wall(&id).is_err());
}

#[test]
fn a_dragged_end_stays_on_its_own_stretch_of_road() {
    let mut s = stadium();
    let length = s.editor().layout().length_m;
    let (from, to) = (road_point(&s, 50.0, -1.0), road_point(&s, 150.0, -1.0));
    let id = s.add_wall_between("concrete", from, to, false).unwrap();
    // The pointer is on the road half a lap away; the end moves towards it, but no
    // further than one drag's reach from where it was (T-153).
    s.move_wall_handle(&format!("{id}/end"), road_point(&s, length / 2.0, 0.0))
        .unwrap();
    let after = s.walls()[0].length_m;
    assert!(after <= 100.0 + DRAG_REACH_M + 1.0, "{after}");
    assert!(after > 100.0, "{after}");
    // A handle of a wall that is not there is refused, not followed.
    assert!(s.move_wall_handle("w99/start", [0.0, 0.0]).is_err());
}

#[test]
fn a_second_click_is_limited_to_the_first_clicks_road() {
    let mut s = stadium();
    let length = s.editor().layout().length_m;
    let (from, to) = (
        road_point(&s, 50.0, -1.0),
        road_point(&s, length / 2.0, -1.0),
    );
    // Half a lap away is beyond the reach, so the wall ends at the reach, not there.
    s.add_wall_between("concrete", from, to, false).unwrap();
    assert!(s.walls()[0].length_m <= ADD_REACH_M + 1.0);
}

#[test]
fn the_end_of_a_wall_is_where_its_station_is() {
    let mut s = stadium();
    let (from, to) = (road_point(&s, 50.0, -1.0), road_point(&s, 150.0, -1.0));
    let id = s.add_wall_between("concrete", from, to, false).unwrap();
    assert!((s.wall_end_s(&id, WallEnd::Start).unwrap() - 50.0).abs() < 1.0);
    assert!((s.wall_end_s(&id, WallEnd::End).unwrap() - 150.0).abs() < 1.0);
    assert_eq!(s.wall_end_s("nope", WallEnd::End), None);
}

#[test]
fn layers_show_in_the_view_and_refuse_bad_counts() {
    let mut s = stadium();
    let (from, to) = (road_point(&s, 50.0, -1.0), road_point(&s, 150.0, -1.0));
    let id = s.add_wall_between("armco", from, to, false).unwrap();
    let plain = s.walls()[0].thickness_m;
    s.set_wall_layers(&id, 2, true).unwrap();
    let view = s.walls()[0].clone();
    assert_eq!((view.layers, view.ad), (2, true));
    assert!(view.thickness_m > plain);
    assert!(s.set_wall_layers(&id, 4, false).is_err());
    assert!(s.set_wall_layers(&id, -1, false).is_err());
    assert!(s.set_wall_layers("w99", 1, false).is_err());
}
