//! Unit tests for the pit lane edits the UI makes.

use serde_json::json;

use super::*;
use crate::session::tests::stadium;
use stb_core::pit::Side;

/// The stadium with a pit lane beside its first straight.
fn with_pit() -> Session {
    let mut s = stadium();
    s.add_pit_lane(0).expect("pit lane");
    s
}

/// The handle `id`'s map position.
fn handle(s: &Session, id: &str) -> [f64; 2] {
    let h = s
        .pit_handles()
        .into_iter()
        .find(|h| h.id == id)
        .expect("handle");
    [f64::from(h.at[0]), f64::from(h.at[1])]
}

/// The map point `metres` to the left of map point `at`, across the track there.
fn left_of(s: &Session, at: [f64; 2], metres: f64) -> (f64, f64) {
    let layout = s.editor().layout();
    let (along, _) = layout.position_of(at[0], -at[1], None);
    let heading = layout.track_at(along).pose.heading;
    (
        at[0] - metres * heading.sin(),
        at[1] - metres * heading.cos(),
    )
}

/// The pit lane of `s`.
fn spec(s: &Session) -> &stb_core::pit::PitLaneSpec {
    s.editor().document().pit_lane().unwrap()
}

/// The map point halfway along the default entry blend.
fn entry_blend_middle(s: &Session) -> [f64; 2] {
    let (from, to) = s.pit_blend_ends().unwrap().of(PitEnd::Entry);
    let point = stb_core::pit::BlendPoint {
        id: String::new(),
        along: 0.5,
        offset_m: 0.0,
    };
    let (x, y) = stb_core::pit::pushed(from, to, &point);
    [x, -y]
}

#[test]
fn the_lane_adds_and_removes() {
    let mut s = stadium();
    s.add_pit_lane(0).unwrap();
    assert!(s.add_pit_lane(0).is_err());
    s.remove_pit_lane().unwrap();
    assert!(!s.has_pit_lane());
}

/// The map point `beyond_m` outside the road's edge on `side`, at distance `s` along it.
fn beside_road(s: &Session, along: f64, side: Side, beyond_m: f64) -> [f64; 2] {
    let pose = stb_core::pit::beside_track(s.editor().layout(), along, side, beyond_m);
    [pose.x, -pose.y]
}

#[test]
fn the_entry_drags_back_past_the_start_line() {
    let mut s = with_pit();
    let side = spec(&s).entry.at.side;
    let lap = s.editor().layout().length_m;
    s.move_pit_handle("entry", beside_road(&s, lap - 30.0, side, 3.0))
        .unwrap();
    let at = &spec(&s).entry.at;
    let last = s.editor().document().ids().last().unwrap().clone();
    assert_eq!(
        (at.station.element.as_str(), at.side),
        (last.as_str(), side)
    );
}

#[test]
fn a_merge_slid_along_the_road_keeps_its_side() {
    let mut s = with_pit();
    let side = spec(&s).exit.at.side;
    // On the road, just over the centreline from the lane: still the lane's side.
    let along = stb_core::pit::station_of(
        &spec(&s).exit.at,
        s.editor().document().ids(),
        s.editor().layout(),
    )
    .unwrap();
    let half = s.editor().layout().track_at(along).half_width;
    s.move_pit_handle(
        "exit",
        beside_road(&s, along - 10.0, side.opposite(), -half + 1.0),
    )
    .unwrap();
    assert_eq!(spec(&s).exit.at.side, side);
}

#[test]
fn a_merge_dragged_across_the_track_changes_side() {
    let mut s = with_pit();
    let exit = handle(&s, "exit");
    // Across the road from the exit merge: the road's width plus the lane's to the right.
    let (x, y) = left_of(
        &s,
        exit,
        -(s.editor().layout().track_at(0.0).half_width * 2.0 + 10.0),
    );
    s.move_pit_handle("exit", [x, y]).unwrap();
    let at = &spec(&s).exit.at;
    assert_eq!(at.side, Side::Right);
    assert!(at.station.fraction < 1.0);
    let view = s.pit_view().unwrap().unwrap();
    assert!(!view.can_export);
}

#[test]
fn the_body_handle_moves_the_gap() {
    let mut s = with_pit();
    let body = handle(&s, BODY_HANDLE);
    // Ten metres further out along the track's left normal (map y is south, so flip it).
    let (x, y) = left_of(&s, body, 10.0);
    s.move_pit_handle(BODY_HANDLE, [x, y]).unwrap();
    let gap = spec(&s).anchor.gap_m;
    assert!(
        (gap - (stb_core::pit::DEFAULT_GAP_M + 10.0)).abs() < 0.1,
        "{gap}"
    );
    assert!(s.move_pit_handle("middle", body).is_err());
}

#[test]
fn blend_points_add_drag_and_remove() {
    let mut s = with_pit();
    let id = s.add_blend_point_at(entry_blend_middle(&s)).unwrap();
    assert_eq!(id, "entry/n1");
    let at = handle(&s, &id);
    s.move_pit_handle(&id, [at[0], at[1] - 3.0]).unwrap();
    assert!((spec(&s).entry.points[0].offset_m - 3.0).abs() < 0.2);
    assert!(s.remove_pit_handle(BODY_HANDLE).is_err());
    s.remove_pit_handle(&id).unwrap();
    assert!(spec(&s).entry.points.is_empty());
    assert!(s.add_blend_point_at([5000.0, 5000.0]).is_err());
    s.add_blend_point_at(entry_blend_middle(&s)).unwrap();
    s.reset_blend("entry").unwrap();
    assert!(spec(&s).entry.points.is_empty());
    assert!(s.reset_blend("middle").is_err());
}

#[test]
fn an_exit_blend_point_gets_an_exit_id() {
    let mut s = with_pit();
    let (from, to) = s.pit_blend_ends().unwrap().of(PitEnd::Exit);
    let point = stb_core::pit::BlendPoint {
        id: String::new(),
        along: 0.5,
        offset_m: 0.0,
    };
    let (x, y) = stb_core::pit::pushed(from, to, &point);
    assert_eq!(s.add_blend_point_at([x, -y]).unwrap(), "exit/n1");
}

#[test]
fn edits_without_a_pit_lane_explain_themselves() {
    let mut s = stadium();
    assert!(s.move_pit_handle("entry/n1", [0.0, 0.0]).is_err());
    assert!(s.move_pit_handle(BODY_HANDLE, [0.0, 0.0]).is_err());
    assert!(s.pit_element_kinds().is_empty());
    assert!(s.pit_settings("lane").is_empty());
}

#[test]
fn body_elements_list_and_edit() {
    let mut s = with_pit();
    assert_eq!(s.pit_element_kinds(), ["straight"]);
    s.insert_pit_element("corner", 1).unwrap();
    s.change_pit_kind(1, "straight").unwrap();
    assert_eq!(s.pit_element_kinds(), ["straight", "straight"]);
    assert!(s.change_pit_kind(1, "chicane").is_err());
    assert!(!s.pit_element_fields(1).is_empty());
    assert!(s.pit_element_fields(7).is_empty());
    s.set_pit_field(0, "lengthM", json!(120.0)).unwrap();
    s.remove_pit_element(1).unwrap();
    assert!(s.remove_pit_element(0).is_err());
    assert!(s.insert_pit_element("hairpin", 0).is_err() && s.change_pit_kind(0, "x").is_err());
}

#[test]
fn settings_list_by_group_and_set_by_path() {
    let mut s = with_pit();
    assert_eq!(s.pit_settings("lane").len(), 18);
    assert_eq!(s.pit_settings("entry")[3].name, "/entry/flareM");
    assert!(s.pit_settings("lane").iter().any(|f| f.name == "/profile"));
    s.set_pit_setting("/bodyWidthM", json!(13.0)).unwrap();
    assert_eq!(spec(&s).elements[0].spec.width_m(), 13.0);
    assert_eq!(s.pit_settings("entry")[1].name, "/entry/widthM");
    assert_eq!(s.pit_settings("entry")[2].name, "/entry/taperM");
    assert_eq!(s.pit_settings("exit")[0].name, "/exit/at/side");
    assert!(s.pit_settings("odd").is_empty());
    s.set_pit_setting("/boxes/count", json!(6.0)).unwrap();
    assert_eq!(spec(&s).boxes.count, 6);
    assert!(s.set_pit_setting("/nope", json!(1)).is_err());
}

#[test]
fn blend_handles_split_into_end_and_point() {
    assert_eq!(blend_handle("exit/n4"), Some((PitEnd::Exit, "n4")));
    assert_eq!(blend_handle("entry"), None);
    assert_eq!(blend_handle("side/n1"), None);
}

#[test]
fn the_build_reason_reads_plainly() {
    assert!(no_build().contains("does not build"));
}

#[test]
fn dragging_an_area_handle_sets_the_roads_offset_in_the_pit_area() {
    let mut s = with_pit();
    let centre = handle(&s, "entry_area");
    // Drag it 4 m to the left of the area's centre, then 2 m to the right of it.
    let (x, y) = left_of(&s, centre, 4.0);
    s.move_pit_handle("entry_area", [x, y]).unwrap();
    assert!((spec(&s).entry.area_offset_m - 4.0).abs() < 0.05);
    let (x, y) = left_of(&s, handle(&s, "body"), -2.0);
    s.move_pit_handle("entry_area", [x, y]).unwrap();
    assert!((spec(&s).entry.area_offset_m + 2.0).abs() < 0.05);
    // The exit's handle sets the exit's own offset, and a far drag is held in range.
    let exit = handle(&s, "exit_area");
    let (x, y) = left_of(&s, exit, 500.0);
    s.move_pit_handle("exit_area", [x, y]).unwrap();
    assert_eq!(
        spec(&s).exit.area_offset_m,
        *stb_core::pit::AREA_OFFSET_RANGE_M.end()
    );
    assert!((spec(&s).entry.area_offset_m + 2.0).abs() < 0.05);
}

#[test]
fn a_merge_place_reads_as_element_and_metres() {
    let mut s = with_pit();
    s.editor
        .set_pit_place(
            stb_core::editor::PitPlace::Merge(PitEnd::Exit),
            1,
            0.0,
            Side::Left,
            0,
        )
        .unwrap();
    assert_eq!(s.pit_merge_place("exit"), "Joins element 2, 0 m along it");
    assert_eq!(s.pit_merge_place("middle"), "");
    assert_eq!(stadium().pit_merge_place("entry"), "");
}
