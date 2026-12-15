//! Unit tests for the pit lane's map view and handles.

use super::*;
use crate::session::tests::stadium;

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
    assert_eq!(ids, [ENTRY_HANDLE, BODY_HANDLE, EXIT_HANDLE]);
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
    let mut spec = PitLaneSpec::beside("e1", 100.0, Side::Left);
    assert_eq!(lane_half_width(&spec, PitEnd::Exit), 5.0);
    spec.elements.clear();
    assert_eq!(lane_half_width(&spec, PitEnd::Entry), 0.0);
}
