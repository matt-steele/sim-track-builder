//! Unit tests for the pit lane's map view and handles.

use super::*;
use crate::session::tests::stadium;
use stb_core::pit::{DEFAULT_BOX_LENGTH_M, DEFAULT_BOX_WIDTH_M};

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

#[test]
fn a_track_without_a_pit_lane_draws_nothing() {
    let s = stadium();
    assert!(!s.has_pit_lane());
    assert!(s.pit_view().is_none());
    assert!(s.pit_handles().is_empty());
    assert_eq!(s.pit_handle_at([0.0, 0.0], 100.0), None);
    assert!(s.blend_spot(PitEnd::Entry, [0.0, 0.0]).is_none());
}

#[test]
fn the_view_has_the_lane_boxes_and_limiter() {
    let s = with_pit();
    assert!(s.has_pit_lane());
    let view = s.pit_view().unwrap().unwrap();
    assert!(view.centre.len() > 100);
    assert_eq!(
        (view.left.len(), view.right.len()),
        (view.centre.len(), view.centre.len())
    );
    assert_eq!(view.boxes.len(), view.boxes_wanted);
    // Each box has a rectangle round its spot at the box length by width.
    assert_eq!(view.box_rects.len(), view.boxes.len());
    let rect = view.box_rects[0];
    let side = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    assert!((side(rect[0], rect[1]) - DEFAULT_BOX_LENGTH_M as f32).abs() < 0.01);
    assert!((side(rect[1], rect[2]) - DEFAULT_BOX_WIDTH_M as f32).abs() < 0.01);
    assert!(view.warnings.is_empty() && view.can_export);
    assert_eq!(view.element_starts.len(), 1);
    // The limiter lines go across the lane: their ends are a lane width apart.
    let [start, _] = view.limiter;
    let width = (start[0][0] - start[1][0]).hypot(start[0][1] - start[1][1]);
    assert!((width - stb_core::pit::DEFAULT_PIT_WIDTH_M as f32).abs() < 0.01);
}

#[test]
fn handles_are_the_merges_the_body_and_blend_points() {
    let mut s = with_pit();
    let ids: Vec<String> = s.pit_handles().into_iter().map(|h| h.id).collect();
    assert_eq!(
        ids,
        [
            ENTRY_AREA_HANDLE,
            ENTRY_HANDLE,
            BODY_HANDLE,
            EXIT_AREA_HANDLE,
            EXIT_HANDLE
        ]
    );
    // The entry merge sits on the inside (left) edge where the first straight starts.
    let entry = handle(&s, ENTRY_HANDLE);
    let (offset_s, offset) = s.editor().layout().position_of(entry[0], -entry[1], None);
    assert!(offset_s.abs() < 0.5);
    let road_half = s.editor().layout().track_at(0.0).half_width;
    // A flared merge is a point: the tip's half width out from the edge.
    assert!(
        (offset - (road_half + stb_core::pit::MOUTH_TIP_HALF_M)).abs() < 0.05,
        "{offset}"
    );
    // Without a flare the lane starts square: its own half width out, a narrower one nearer.
    s.set_pit_setting("/entry/flareM", serde_json::json!(0.0))
        .unwrap();
    s.set_pit_setting("/entry/widthM", serde_json::json!(6.0))
        .unwrap();
    let entry = handle(&s, ENTRY_HANDLE);
    let (_, offset) = s.editor().layout().position_of(entry[0], -entry[1], None);
    assert!((offset - (road_half + 3.0)).abs() < 0.05, "{offset}");
    s.editor.add_blend_point(PitEnd::Exit, 0.5, 0.0, 0).unwrap();
    let last = s.pit_handles().pop().unwrap();
    assert_eq!((last.id.as_str(), last.kind), ("exit/n1", "blend"));
}

#[test]
fn picking_finds_the_nearest_handle_in_reach() {
    let s = with_pit();
    let body = handle(&s, BODY_HANDLE);
    assert_eq!(
        s.pit_handle_at([body[0] + 1.0, body[1]], 3.0).as_deref(),
        Some(BODY_HANDLE)
    );
    assert_eq!(s.pit_handle_at([body[0] + 50.0, body[1] + 50.0], 3.0), None);
    // With every handle in reach, the nearest still wins.
    assert_eq!(
        s.pit_handle_at(body, 10_000.0).as_deref(),
        Some(BODY_HANDLE)
    );
}

#[test]
fn blend_spots_are_held_in_range() {
    let s = with_pit();
    let (along, offset) = s.blend_spot(PitEnd::Entry, [-500.0, 500.0]).unwrap();
    assert_eq!(along, *ALONG_RANGE.start());
    assert!(BLEND_OFFSET_RANGE_M.contains(&offset));
}

#[test]
fn names_sides_and_half_widths() {
    assert_eq!(pit_end("entry"), Ok(PitEnd::Entry));
    assert_eq!(pit_end("exit"), Ok(PitEnd::Exit));
    assert!(pit_end("middle").unwrap_err().contains("middle"));
    assert_eq!((side_of(1.0), side_of(-1.0)), (Side::Left, Side::Right));
    // A merge keeps its side on the road and crosses only past the far edge.
    assert_eq!(merge_side(Side::Left, -5.0, 6.0), Side::Left);
    assert_eq!(merge_side(Side::Left, -7.0, 6.0), Side::Right);
    assert_eq!(merge_side(Side::Right, 9.0, 6.0), Side::Left);
    assert_eq!(merge_side(Side::Right, -9.0, 6.0), Side::Right);
    let mut spec = PitLaneSpec::beside("e1", 100.0, Side::Left);
    assert_eq!(lane_half_width(&spec, PitEnd::Exit), 5.0);
    spec.elements.clear();
    assert_eq!(lane_half_width(&spec, PitEnd::Entry), 0.0);
}

#[test]
fn an_area_handle_sits_back_along_the_road_at_its_offset() {
    let mut s = with_pit();
    let body = handle(&s, BODY_HANDLE);
    // With no offset the entry's handle is on the area's centre line, set back from the body.
    let area = handle(&s, ENTRY_AREA_HANDLE);
    let apart = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    assert!((apart(area, body) - AREA_HANDLE_SETBACK_M).abs() < 1e-6);
    // A 3 m offset moves it 3 m across the road, and not the body's handle.
    s.set_pit_setting("/entry/areaOffsetM", serde_json::json!(3.0))
        .unwrap();
    assert_eq!(handle(&s, BODY_HANDLE), body);
    let moved = handle(&s, ENTRY_AREA_HANDLE);
    assert!((apart(area, moved) - 3.0).abs() < 1e-6);
    // The exit's handle is set back the other way: past the body's end, not before it.
    let (exit, entry) = (handle(&s, EXIT_AREA_HANDLE), handle(&s, ENTRY_AREA_HANDLE));
    assert!(exit[0] > entry[0]);
}

#[test]
fn area_handle_ids_name_their_end() {
    assert_eq!(area_handle_end(ENTRY_AREA_HANDLE), Some(PitEnd::Entry));
    assert_eq!(area_handle_end(EXIT_AREA_HANDLE), Some(PitEnd::Exit));
    assert_eq!(area_handle_end(BODY_HANDLE), None);
}

#[test]
fn the_pit_scene_is_built_once_per_document() {
    let mut s = with_pit();
    let scene = s.pit_scene();
    assert!(scene.is_some());
    assert_eq!(scene, s.editor().pit_scene());
    assert_eq!(s.pit_scene(), scene);
    assert_eq!(s.pit_scene.made(), 1);
    // An edit makes a new document, so the lane is built again.
    assert!(s.place_default_kerbs().expect("kerbs") > 0);
    let _ = s.pit_scene();
    assert_eq!(s.pit_scene.made(), 2);
}
