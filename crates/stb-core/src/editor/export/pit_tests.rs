//! Unit tests for the pit lane's scene in an export (T-132).
use super::tests::stadium_editor;

#[test]
fn pit_scene_is_the_lane_and_boxes_the_export_builds() {
    // No pit lane, no scene.
    assert!(stadium_editor().pit_scene().is_none());
    // With one, the scene holds the lane's road and every box, as the shape has them.
    let mut editor = stadium_editor();
    editor.add_pit_lane(0, 0).unwrap();
    let shape = editor.pit_shape().unwrap().unwrap();
    let scene = editor.pit_scene().unwrap();
    assert_eq!(scene.lane.len(), shape.samples.len());
    assert_eq!(scene.boxes.len(), shape.boxes.len());
}
