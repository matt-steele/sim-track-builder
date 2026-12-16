//! Unit tests for the parent module.
use super::*;
use crate::session::runoff::tests::with_area;
use crate::session::tests::stadium;

/// A level ray from 40 m east of `target`, aimed at it.
fn from_side(target: Vec3) -> Ray {
    let eye = target + Vec3::new(40.0, 0.0, 0.0);
    Ray::new(eye, target - eye)
}

#[test]
fn no_areas_draw_nothing_in_3d() {
    let s = stadium();
    assert!(s.runoff_meshes().is_empty() && s.runoff_knobs().is_empty());
}

#[test]
fn an_area_draws_its_ground_and_a_knob_per_point() {
    let s = with_area();
    let meshes = s.runoff_meshes();
    assert_eq!(meshes.len(), 1);
    assert_eq!(meshes[0].surface, "gravel");
    let arrays = &meshes[0].arrays;
    assert!(arrays.indices.len() >= 3 && arrays.positions.len() == arrays.normals.len());
    // A flat track: every vertex sits the preview lift above level ground.
    assert!(
        arrays
            .positions
            .iter()
            .all(|p| (f64::from(p[1]) - AREA_PREVIEW_LIFT_M).abs() < 1e-4)
    );
    let knobs = s.runoff_knobs();
    let ids: Vec<&str> = knobs.iter().map(|k| k.id.as_str()).collect();
    assert_eq!(ids, ["a1/0", "a1/1"]);
    assert!(knobs[0].at.y.abs() < 1e-9 && knobs[0].height_offset_m == 0.0);
}

#[test]
fn a_broken_area_draws_no_ground_but_keeps_its_knobs() {
    let mut s = with_area();
    s.set_field(0, "lengthM", serde_json::json!(5.0))
        .expect("shorter");
    assert!(s.runoff_meshes().is_empty());
    assert_eq!(s.runoff_knobs().len(), 2);
}

#[test]
fn dragging_a_knob_raises_the_point_in_one_undo_step() {
    let mut s = with_area();
    let at = s.runoff_knobs()[0].at;
    s.grab_runoff("a1/0", &from_side(at)).unwrap();
    assert!(s.drag_runoff(&from_side(at + UP * 1.0)).unwrap());
    assert!(s.drag_runoff(&from_side(at + UP * 2.5)).unwrap());
    let knob = &s.runoff_knobs()[0];
    assert!((knob.height_offset_m - 2.5).abs() < 1e-6 && (knob.at.y - 2.5).abs() < 1e-6);
    assert!(s.end_runoff_drag());
    assert!(!s.drag_runoff(&from_side(at + UP * 9.0)).unwrap());
    assert!(!s.end_runoff_drag());
    assert!(s.undo());
    assert_eq!(s.runoff_knobs()[0].height_offset_m, 0.0);
}

#[test]
fn bad_grabs_and_refused_heights_are_reported() {
    let mut s = with_area();
    let at = s.runoff_knobs()[0].at;
    assert!(s.grab_runoff("a1/9", &from_side(at)).is_err());
    // Straight down the knob's axis cannot drive a height drag.
    let down = Ray::new(at + UP * 10.0, UP * -1.0);
    assert!(s.grab_runoff("a1/0", &down).is_err());
    // A level ray that never changes height moves nothing; a huge one is refused.
    s.grab_runoff("a1/0", &from_side(at)).unwrap();
    assert!(!s.drag_runoff(&Ray::new(at + UP * 5.0, UP)).unwrap());
    assert!(s.drag_runoff(&from_side(at + UP * 500.0)).is_err());
}

#[test]
fn the_ground_is_kept_while_the_areas_stay_the_same() {
    // Asking again, and edits that leave the areas alone, solve nothing new.
    let mut s = with_area();
    let meshes = s.runoff_meshes();
    let stamp = s.runoff_ground_stamp();
    assert_eq!(s.runoff_ground_stamp(), stamp);
    assert!(s.place_default_kerbs().expect("kerbs") > 0);
    assert_eq!(s.runoff_ground_stamp(), stamp);
    assert_eq!(s.runoff_meshes(), meshes);
}

#[test]
fn the_ground_is_solved_again_when_an_area_changes() {
    // Raising a boundary point changes the outline, so the stamp and the meshes move on.
    let mut s = with_area();
    let (meshes, stamp) = (s.runoff_meshes(), s.runoff_ground_stamp());
    let at = s.runoff_knobs()[0].at;
    s.grab_runoff("a1/0", &from_side(at)).unwrap();
    assert!(s.drag_runoff(&from_side(at + UP * 2.0)).unwrap());
    assert_ne!(s.runoff_ground_stamp(), stamp);
    assert_ne!(s.runoff_meshes(), meshes);
    // Undo brings back the first outline: the same meshes, solved once more.
    assert!(s.undo());
    assert_eq!(s.runoff_meshes(), meshes);
}

#[test]
fn the_stamp_counts_the_ground_with_no_areas_too() {
    // No areas is a result like any other: made once, then kept.
    let s = stadium();
    let stamp = s.runoff_ground_stamp();
    assert_eq!((stamp, s.runoff_ground_stamp()), (1, 1));
}

#[test]
fn solve_ground_of_no_outlines_is_empty() {
    assert!(solve_ground(&[]).is_empty());
}
