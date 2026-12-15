//! Unit tests for the parent module.
use stb_core::photo::{MAX_IMAGE_BYTES, START_OPACITY};

use super::*;

/// True when two map points are the same to within a millimetre.
fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-3
}

/// A session holding a 2:1 photo (200 by 100 px), unturned.
fn session() -> Session {
    let mut s = Session::default();
    s.load_photo("image/jpeg", &[1, 2, 3], (200, 100)).unwrap();
    s
}

#[test]
fn map_and_plan_points_flip_y() {
    assert_eq!(to_plan([3.0, 4.0]), (3.0, -4.0));
    assert_eq!(to_map((3.0, -4.0)), [3.0, 4.0]);
}

#[test]
fn handle_names_are_known_or_refused() {
    assert_eq!(Handle::from_name(PHOTO_MOVE), Ok(Handle::Move));
    assert_eq!(Handle::from_name(PHOTO_TURN), Ok(Handle::Turn));
    assert_eq!(Handle::from_name(PHOTO_SCALE), Ok(Handle::Scale));
    assert!(Handle::from_name("spin").unwrap_err().contains("spin"));
}

#[test]
fn a_loaded_photo_shows_its_frame_and_image() {
    let s = session();
    let v = s.photo_view().unwrap();
    assert!(v.has_image && !v.locked && !v.hidden);
    assert_eq!(v.opacity, START_OPACITY);
    assert_eq!(v.rotation_deg, 0.0);
    // Bottom-left is south-west: on the map, west and further down (larger y).
    let [bl, br, tr, tl] = v.corners;
    assert!(bl[0] < br[0] && bl[1] > tl[1]);
    assert!(near(
        [f32::midpoint(bl[0], tr[0]), f32::midpoint(bl[1], tr[1])],
        v.centre
    ));
    // The frame is half as tall as it is wide.
    let width = br[0] - bl[0];
    assert!((f64::from(width) - v.width_m).abs() < 1e-3);
    assert!(((bl[1] - tl[1]) - width / 2.0).abs() < 1e-3);
    // The bytes come back for the texture.
    assert_eq!(
        s.photo_image(),
        Some(("image/jpeg".to_owned(), vec![1, 2, 3]))
    );
}

#[test]
fn no_photo_means_no_view_and_load_checks_the_image() {
    let mut s = Session::default();
    assert!(s.photo_view().is_none());
    assert!(s.photo_image().is_none());
    assert!(
        s.load_photo("image/jpeg", &[1], (0, 10))
            .unwrap_err()
            .contains("no pixels")
    );
    assert!(
        s.load_photo("image/gif", &[1], (1, 1))
            .unwrap_err()
            .contains("gif")
    );
    let huge = vec![0; MAX_IMAGE_BYTES + 1];
    assert!(s.load_photo("image/png", &huge, (1, 1)).is_err());
    assert!(s.photo_view().is_none());
}

#[test]
fn a_move_drag_follows_the_pointer_and_is_one_undo_step() {
    let mut s = session();
    let start = s.photo_view().unwrap().centre;
    s.begin_photo_drag(PHOTO_MOVE, [0.0, 0.0]).unwrap();
    assert!(s.photo_dragging());
    s.drag_photo_to([5.0, 5.0]).unwrap();
    s.drag_photo_to([10.0, -20.0]).unwrap();
    s.end_photo_drag();
    assert!(!s.photo_dragging());
    let centre = s.photo_view().unwrap().centre;
    assert!(near(centre, [start[0] + 10.0, start[1] - 20.0]));
    // One undo puts it back.
    assert!(s.undo());
    assert!(near(s.photo_view().unwrap().centre, start));
}

#[test]
fn turn_and_scale_drags_measure_from_the_centre() {
    let mut s = session();
    let c = s.photo_view().unwrap().centre;
    let (cx, cy) = (f64::from(c[0]), f64::from(c[1]));
    // East of the centre to north of it on the map (smaller y): a quarter turn anticlockwise.
    s.begin_photo_drag(PHOTO_TURN, [cx + 10.0, cy]).unwrap();
    s.drag_photo_to([cx, cy - 10.0]).unwrap();
    assert!((s.photo_view().unwrap().rotation_deg - 90.0).abs() < 1e-6);
    // Twice as far from the centre: twice as wide.
    let width = s.photo_view().unwrap().width_m;
    s.begin_photo_drag(PHOTO_SCALE, [cx + 10.0, cy]).unwrap();
    s.drag_photo_to([cx + 20.0, cy]).unwrap();
    // The centre comes back as f32, so allow for its rounding.
    assert!((s.photo_view().unwrap().width_m / (width * 2.0) - 1.0).abs() < 1e-4);
}

#[test]
fn drags_are_refused_without_a_photo_a_handle_or_while_locked() {
    let mut s = Session::default();
    assert!(s.begin_photo_drag(PHOTO_MOVE, [0.0, 0.0]).is_err());
    assert!(
        s.drag_photo_to([1.0, 1.0])
            .unwrap_err()
            .contains("no photo handle")
    );
    let mut s = session();
    assert!(s.begin_photo_drag("spin", [0.0, 0.0]).is_err());
    s.set_photo_locked(true).unwrap();
    assert!(
        s.begin_photo_drag(PHOTO_MOVE, [0.0, 0.0])
            .unwrap_err()
            .contains("locked")
    );
    assert!(!s.photo_dragging());
    // A drag that began unlocked is refused once locked mid-way.
    s.set_photo_locked(false).unwrap();
    s.begin_photo_drag(PHOTO_MOVE, [0.0, 0.0]).unwrap();
    s.set_photo_locked(true).unwrap();
    assert!(s.drag_photo_to([1.0, 1.0]).unwrap_err().contains("locked"));
}

#[test]
fn two_marks_scale_about_the_first_on_the_map() {
    let mut s = session();
    let width = s.photo_view().unwrap().width_m;
    // Marks 10 m apart on the map that are really 30 m apart.
    s.scale_photo_by_marks([0.0, 0.0], [0.0, 10.0], 30.0)
        .unwrap();
    assert!((s.photo_view().unwrap().width_m - width * 3.0).abs() < 1e-6);
    assert!(
        s.scale_photo_by_marks([0.0, 0.0], [0.0, 0.1], 30.0)
            .is_err()
    );
}

#[test]
fn settings_change_and_remove_clears_everything() {
    let mut s = session();
    s.set_photo_opacity(0.4).unwrap();
    s.set_photo_hidden(true).unwrap();
    let v = s.photo_view().unwrap();
    assert_eq!((v.opacity, v.hidden), (0.4, true));
    assert!(s.set_photo_opacity(2.0).is_err());
    s.begin_photo_drag(PHOTO_MOVE, [0.0, 0.0]).unwrap();
    s.remove_photo().unwrap();
    assert!(s.photo_view().is_none() && !s.photo_dragging());
    assert!(s.remove_photo().is_err());
    assert!(s.set_photo_hidden(false).is_err());
}

#[test]
fn loading_a_new_photo_ends_any_drag() {
    let mut s = session();
    s.begin_photo_drag(PHOTO_MOVE, [0.0, 0.0]).unwrap();
    s.load_photo("image/png", &[9], (10, 10)).unwrap();
    assert!(!s.photo_dragging());
    assert_eq!(s.photo_image().unwrap().0, "image/png");
}
