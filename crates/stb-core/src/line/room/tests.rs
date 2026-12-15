//! Unit tests for a point's drag room.

use super::*;
use crate::line::AddedPoint;
use crate::line::test_support::{line, line_with, one_corner};

#[test]
fn names_map_to_addable_kinds() {
    assert_eq!(HandleKind::from_name("apex"), Some(HandleKind::Apex));
    assert_eq!(HandleKind::from_name("point"), None);
    assert_eq!(HandleKind::from_name("bogus"), None);
}

#[test]
fn own_points_keep_their_range_and_added_points_run_to_their_neighbours() {
    let l = one_corner();
    let base = line(&l);
    let apex = &base.handles[1];
    assert_eq!(
        point_room(&base, apex, l.length_m),
        (apex.min_track_s, apex.max_track_s)
    );
    let added = [AddedPoint {
        id: "u1".into(),
        track_s: 5.0,
        offset_m: 0.0,
        kind: None,
    }];
    let edited = line_with(&l, &crate::line::HandleEdits::new(), &added);
    let point = edited.handles.iter().find(|h| h.added).unwrap();
    let entry = edited
        .handles
        .iter()
        .find(|h| h.kind == HandleKind::Entry)
        .unwrap();
    assert_eq!(
        point_room(&edited, point, l.length_m),
        (0.0, entry.track_s - NEIGHBOUR_GAP_M)
    );
}

#[test]
fn an_added_point_after_the_corner_starts_past_its_exit() {
    let l = one_corner();
    let exit_s = line(&l)
        .handles
        .iter()
        .find(|h| h.kind == HandleKind::Exit)
        .unwrap()
        .track_s;
    let added = [AddedPoint {
        id: "u1".into(),
        track_s: exit_s.midpoint(l.length_m),
        offset_m: 0.0,
        kind: None,
    }];
    let edited = line_with(&l, &crate::line::HandleEdits::new(), &added);
    let point = edited.handles.iter().find(|h| h.added).unwrap();
    let (from, to) = point_room(&edited, point, l.length_m);
    assert!(
        from > 0.0 && from <= point.track_s && to >= point.track_s,
        "{from} {to}"
    );
}
