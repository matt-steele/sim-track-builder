//! Unit tests for the pit lane's scene and paint in an export (T-132, T-136).
use super::tests::stadium_editor;
use super::*;
use crate::kn5::read_kn5;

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

#[test]
fn pit_lane_paint_exports_as_visual_only_meshes_and_can_be_switched_off() {
    use crate::kn5::probe::is_ground_mesh;
    let spec = ExportSpec::new("stb_test");
    let kn5_of = |editor: &Editor| {
        let built = editor.build_export(&spec).unwrap();
        read_kn5(built.files.get("stb_test.kn5").unwrap()).unwrap()
    };
    // A new pit lane is painted: yellow and white meshes that no physics reads.
    let mut editor = stadium_editor();
    editor.add_pit_lane(0, 0).unwrap();
    let kn5 = kn5_of(&editor);
    let paint: Vec<&str> = kn5
        .root
        .walk()
        .iter()
        .map(|n| n.name.as_str())
        .filter(|n| n.starts_with("MARKS"))
        .collect();
    assert!(paint.len() >= 2, "{paint:?}");
    assert!(paint.iter().all(|n| !is_ground_mesh(n)));
    let textures: Vec<&str> = kn5.textures.iter().map(|t| t.name.as_str()).collect();
    assert!(textures.contains(&"paint_yellow.dds") && textures.contains(&"paint_white.dds"));
    // A line width of zero turns every marking off, and so does leaving the edge line
    // off: no paint meshes, no paint materials.
    editor.set_edge_lines(false, 1).unwrap();
    editor
        .set_pit_setting("/markings/lineWidthM", serde_json::json!(0.0), 1)
        .unwrap();
    let kn5 = kn5_of(&editor);
    assert!(!kn5.root.walk().iter().any(|n| n.name.starts_with("MARKS")));
    assert!(!kn5.textures.iter().any(|t| t.name.starts_with("paint_")));
}
