//! Unit tests for holding a layout still while it is edited.

use super::*;
use crate::layout::{Pose, build_layout};

/// Tolerance for positions and angles.
const EPS: f64 = 1e-6;

/// The default document and its layout.
fn default_pair() -> (Document, Layout) {
    let doc = Document::default();
    let layout = build_layout(doc.track()).expect("builds");
    (doc, layout)
}

#[test]
fn an_anchor_keeps_points_for_every_element() {
    let (doc, layout) = default_pair();
    let anchor = Anchor::of(&doc, &layout);
    assert_eq!(anchor.elements.len(), doc.ids().len());
    assert!(
        anchor
            .elements
            .values()
            .all(|e| e.points.len() == ANCHOR_POINTS_PER_ELEMENT && e.length_m > 0.0)
    );
}

#[test]
fn an_unchanged_layout_needs_no_motion() {
    let (doc, layout) = default_pair();
    let motion = Anchor::of(&doc, &layout)
        .motion_to(&doc, &layout)
        .expect("shares elements");
    assert!(motion.angle.abs() < EPS && motion.dx.abs() < EPS && motion.dy.abs() < EPS);
}

#[test]
fn a_moved_layout_is_moved_back() {
    let (doc, layout) = default_pair();
    let anchor = Anchor::of(&doc, &layout);
    let mut moved = doc.clone();
    moved.track.start = Some(Pose {
        x: 30.0,
        y: -10.0,
        heading: 0.4,
    });
    let moved_layout = build_layout(moved.track()).expect("builds");
    let motion = anchor.motion_to(&moved, &moved_layout).expect("fits");
    moved.move_by(motion);
    let start = moved.track().start.expect("set");
    assert!(start.x.abs() < 1e-3 && start.y.abs() < 1e-3 && start.heading.abs() < 1e-3);
}

#[test]
fn layouts_with_no_shared_element_have_no_motion() {
    let (doc, layout) = default_pair();
    let anchor = Anchor::of(&doc, &layout);
    let other = Document::from_track(
        doc.track().clone(),
        vec!["x1".into(), "x2".into(), "x3".into()],
        doc.meta().clone(),
    );
    assert_eq!(anchor.motion_to(&other, &layout), None);
    assert_eq!(Anchor::default().motion_to(&doc, &layout), None);
}

#[test]
fn moving_keeps_the_rotation_setting_and_moves_the_drawn_start() {
    let (mut doc, _) = default_pair();
    doc.track.rotation_rad = Some(0.5);
    doc.move_by(RigidMotion {
        angle: 0.25,
        dx: 3.0,
        dy: 4.0,
    });
    assert_eq!(doc.track().rotation_rad, Some(0.5));
    // The drawn start (rotated by the setting) is the moved origin pose.
    let drawn = rotate_pose(doc.track().start.expect("set"), 0.5);
    assert!((drawn.x - 3.0).abs() < EPS && (drawn.y - 4.0).abs() < EPS);
    assert!((drawn.heading - 0.75).abs() < EPS);
}

#[test]
fn points_of_finds_kept_elements_only() {
    let (doc, layout) = default_pair();
    let anchor = Anchor::of(&doc, &layout);
    assert_eq!(
        anchor.points_of("e1").map(<[PlanPoint]>::len),
        Some(ANCHOR_POINTS_PER_ELEMENT)
    );
    assert_eq!(anchor.points_of("nope"), None);
}

#[test]
fn the_longest_untouched_stretch_is_held() {
    let (doc, layout) = default_pair();
    let anchor = Anchor::of(&doc, &layout);
    // Nothing changed: everything is held.
    assert_eq!(anchor.held_run(&doc), vec![0, 1, 2]);
    // Changing the corner leaves two single-element stretches; the longer is held.
    let mut edited = doc.clone();
    edited.set_field(1, "turnDeg", 45.0.into()).expect("set");
    let lengths = [layout.element_length_m(0), layout.element_length_m(2)];
    let longer = if lengths[1] > lengths[0] { 2 } else { 0 };
    assert_eq!(anchor.held_run(&edited), vec![longer]);
}

#[test]
fn an_inserted_element_breaks_the_stretch() {
    let (doc, layout) = default_pair();
    let anchor = Anchor::of(&doc, &layout);
    let mut edited = doc.clone();
    edited
        .insert(crate::editor::ElementKind::Straight, 1)
        .expect("insert");
    // e1 and e2 are no longer joined, so the stretch is e2 then e3 (indexes 2 and 3).
    assert!(!anchor.still_joined(&edited, 1) && anchor.still_joined(&edited, 3));
    assert_eq!(anchor.held_run(&edited), vec![2, 3]);
}

#[test]
fn with_every_element_changed_the_whole_layout_is_fitted() {
    let (doc, layout) = default_pair();
    let anchor = Anchor::of(&doc, &layout);
    let mut edited = doc.clone();
    edited.set_all_widths(12.0);
    assert!(anchor.held_run(&edited).is_empty());
    let edited_layout = build_layout(edited.track()).expect("builds");
    assert!(anchor.motion_to(&edited, &edited_layout).is_some());
}
