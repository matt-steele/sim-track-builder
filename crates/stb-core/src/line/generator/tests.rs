//! Unit tests for the widest-arc line, ported from the web app's generator, handle-edit,
//! contract and circuit tests (LINE-1 to LINE-5, TRK-12).

use super::*;
use crate::layout::{CornerSpec, ElementSpec, TurnDirection};
use crate::line::HandleEdit;
use crate::line::test_support::{
    MARGIN_M, chicane, corner, layout, line, line_with, offset_near, one_corner, oval, straight,
    worst_margin_violation,
};

/// A corner element from the test defaults, changed by `f`.
fn corner_with(f: impl FnOnce(&mut CornerSpec)) -> ElementSpec {
    let mut c = corner(TurnDirection::Left);
    f(&mut c);
    ElementSpec::Corner(c)
}

/// Edits holding one entry.
fn edit(id: &str, along_m: f64, offset_m: f64, removed: bool) -> HandleEdits {
    HandleEdits::from([(
        id.to_string(),
        HandleEdit {
            along_m,
            offset_m,
            removed,
        },
    )])
}

#[test]
fn names_itself() {
    assert_eq!(WidestArcLine.id(), "line/widest-arc");
    assert!(WidestArcLine.description().contains("minimum-curvature"));
}

#[test]
fn uses_outside_inside_outside_and_mirrors_on_a_right_corner() {
    let l = line(&one_corner());
    let kinds: Vec<_> = l.handles.iter().map(|h| h.kind).collect();
    assert_eq!(
        kinds,
        [HandleKind::Entry, HandleKind::Apex, HandleKind::Exit]
    );
    let ids: Vec<_> = l.handles.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids, ["c0-entry", "c0-apex-0", "c0-exit"]);
    assert!(
        l.handles[0].offset_m < -2.5 && l.handles[1].offset_m > 2.5 && l.handles[2].offset_m < -2.5
    );
    assert!(offset_near(&l, l.handles[1].track_s) > 2.5);
    let right = line(&layout(
        vec![
            straight(None),
            corner_with(|c| c.direction = TurnDirection::Right),
            straight(None),
        ],
        false,
    ));
    for (a, b) in l.handles.iter().zip(&right.handles) {
        assert!((a.offset_m + b.offset_m).abs() < 1e-9);
    }
}

#[test]
fn a_double_apex_gets_two_apex_handles_and_a_chicane_runs_apex_to_apex() {
    let double = line(&layout(
        vec![
            straight(None),
            corner_with(|c| c.apex_type = crate::layout::ApexType::Multi),
            straight(None),
        ],
        false,
    ));
    let apexes: Vec<_> = double
        .handles
        .iter()
        .filter(|h| h.kind == HandleKind::Apex)
        .map(|h| h.id.clone())
        .collect();
    assert_eq!(apexes, ["c0-apex-0", "c0-apex-1"]);
    let ch = line(&layout(
        [vec![straight(None)], chicane(), vec![straight(None)]].concat(),
        false,
    ));
    let shape: Vec<_> = ch
        .handles
        .iter()
        .map(|h| (h.corner_index, h.kind))
        .collect();
    assert_eq!(
        shape,
        [
            (Some(0), HandleKind::Entry),
            (Some(0), HandleKind::Apex),
            (Some(1), HandleKind::Apex),
            (Some(1), HandleKind::Exit)
        ]
    );
    assert!(ch.handles[1].offset_m > 0.0 && ch.handles[2].offset_m < 0.0);
}

#[test]
fn drives_the_centreline_with_no_corners_and_cuts_the_inside_of_a_hairpin() {
    let flat = line(&layout(vec![straight(None), straight(None)], false));
    assert!(flat.handles.is_empty());
    assert!(flat.points.iter().all(|p| p.offset_m.abs() < 1e-9));
    let hairpin = layout(
        vec![
            straight(None),
            corner_with(|c| {
                c.tightness = 1.0;
                c.turn_deg = 180.0;
            }),
            straight(None),
        ],
        false,
    );
    assert!(line(&hairpin).length_m < hairpin.length_m);
}

#[test]
fn starts_and_ends_with_the_track_and_stays_inside_without_kinks() {
    let l = one_corner();
    let ln = line(&l);
    assert!(ln.points[0].track_s.abs() < 1e-6);
    assert!((ln.points[ln.points.len() - 1].track_s - l.length_m).abs() < 1e-6);
    let busy = layout(
        [
            vec![straight(None), corner_with(|c| c.turn_deg = 120.0)],
            chicane(),
            vec![
                corner_with(|c| c.apex_type = crate::layout::ApexType::Multi),
                straight(None),
            ],
        ]
        .concat(),
        false,
    );
    let ln = line(&busy);
    assert!(worst_margin_violation(&busy, &ln) <= 1e-6);
    // Heading is the integral of curvature; a kink would turn it with no curvature to account for it.
    let step = ln.length_m / (ln.points.len() - 1) as f64;
    for w in ln.points.windows(2) {
        let expected = 0.5 * (w[0].curvature + w[1].curvature) * step;
        assert!((w[1].heading - w[0].heading - expected).abs() < 0.02 + 0.5 * expected.abs());
    }
}

#[test]
fn no_edits_give_the_default_line_and_removed_points_drop_out() {
    let l = one_corner();
    assert_eq!(line_with(&l, &HandleEdits::new(), &[]), line(&l));
    let removed = line_with(&l, &edit("c0-apex-0", 0.0, 0.0, true), &[]);
    let kinds: Vec<_> = removed.handles.iter().map(|h| h.kind).collect();
    assert_eq!(kinds, [HandleKind::Entry, HandleKind::Exit]);
}

#[test]
fn a_moved_apex_carries_the_line_and_is_clamped_off_the_track() {
    let l = one_corner();
    let base = line(&l);
    let apex = &base.handles[1];
    let moved = line_with(&l, &edit(&apex.id, 0.0, 0.5, false), &[]);
    assert!(moved.handles[1].edited && moved.handles[1].offset_m == 0.5);
    assert!((offset_near(&moved, apex.track_s) - 0.5).abs() < 0.5);
    let along = line_with(&l, &edit(&apex.id, 6.0, apex.offset_m, false), &[]);
    assert!((along.handles[1].track_s - apex.track_s - 6.0).abs() < 1e-9);
    let wild = line_with(&l, &edit(&apex.id, 500.0, 40.0, false), &[]);
    let h = &wild.handles[1];
    assert!(
        h.track_s == h.max_track_s
            && h.max_track_s < base.handles[2].track_s
            && h.min_track_s > base.handles[0].track_s
    );
    assert!(h.offset_m < 4.0 - MARGIN_M);
    assert!(worst_margin_violation(&l, &wild) <= 1e-6);
}

#[test]
fn added_points_join_in_driving_order_and_off_track_ones_drop() {
    let l = one_corner();
    let added = [
        AddedPoint {
            id: "u1".into(),
            track_s: 20.0,
            offset_m: 1.5,
            kind: Some(HandleKind::Apex),
        },
        AddedPoint {
            id: "u2".into(),
            track_s: 30.0,
            offset_m: 50.0,
            kind: None,
        },
        AddedPoint {
            id: "u3".into(),
            track_s: -5.0,
            offset_m: 0.0,
            kind: None,
        },
    ];
    let ln = line_with(&l, &HandleEdits::new(), &added);
    let first = &ln.handles[0];
    assert_eq!(
        (
            first.id.as_str(),
            first.kind,
            first.edited,
            first.added,
            first.corner_index
        ),
        ("u1", HandleKind::Apex, true, true, None)
    );
    assert!((offset_near(&ln, 20.0) - 1.5).abs() < 0.5);
    let u2 = ln.handles.iter().find(|h| h.id == "u2").unwrap();
    assert_eq!(u2.kind, HandleKind::Point);
    assert!(u2.offset_m < 4.0 - MARGIN_M);
    assert!(ln.handles.iter().all(|h| h.id != "u3"));
}

#[test]
fn a_circuit_line_meets_itself_in_place_heading_and_curvature() {
    let l = oval();
    let ln = line(&l);
    let (first, last) = (ln.points[0], ln.points[ln.points.len() - 1]);
    assert!((last.x - first.x).hypot(last.y - first.y) < 1e-6);
    assert!(((last.heading - first.heading).cos() - 1.0).abs() < 1e-9);
    assert!((ln.points[1].curvature - first.curvature).abs() < 0.01);
    // The open version of the same track starts elsewhere.
    let half = corner_with(|c| c.turn_deg = 180.0);
    let open = layout(
        vec![
            straight(Some(60.0)),
            half.clone(),
            straight(Some(60.0)),
            half,
        ],
        false,
    );
    assert!((line(&open).points[0].offset_m - first.offset_m).abs() > 1e-3);
}

#[test]
fn a_track_shorter_than_the_control_step_still_gets_rows() {
    // A track shorter than the control step still gets the minimum row count.
    let tiny = layout(vec![straight(Some(1.0))], false);
    let (rows, usable) = build_rows(&tiny, &[], MARGIN_M);
    assert_eq!(
        (rows.x.len(), usable.len()),
        (MIN_ROW_STEPS + 1, MIN_ROW_STEPS + 1)
    );
    assert!(line(&tiny).points.len() >= 2);
}
