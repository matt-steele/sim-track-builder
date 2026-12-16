//! Unit tests for the preview's road wear.

use super::*;
use crate::editor::{Document, FileMeta};
use crate::export::ExportSpec;
use crate::kn5::read_kn5;
use crate::pit::test_support::{ids, stadium_spec};
use crate::texture::decode_dds;

#[test]
fn the_preview_wear_is_the_exports() {
    // The stadium's exported road macro decodes to the preview's image, to within
    // the block compression's error.
    let mut editor = Editor::default();
    editor
        .open(
            Document::from_track(stadium_spec(), ids(), FileMeta::default()),
            0,
        )
        .unwrap();
    let spec = ExportSpec {
        texture_side: 64,
        ..ExportSpec::new("stadium")
    };
    let built = editor.build_export(&spec).unwrap();
    let kn5 = read_kn5(built.files.get("stadium.kn5").unwrap()).unwrap();
    let texture = kn5
        .textures
        .iter()
        .find(|t| t.name == "road_macro.dds")
        .unwrap();
    let (exported, _) = decode_dds(&texture.data).unwrap();
    let preview = editor.road_macro_image(64).unwrap();
    assert_eq!(preview.width(), exported.width());
    let worn = preview.rgba().chunks(4).filter(|p| p[0] < u8::MAX).count();
    assert!(worn > 0, "the band is painted");
    let off = preview
        .rgba()
        .iter()
        .zip(exported.rgba())
        .filter(|(a, b)| a.abs_diff(**b) > 24)
        .count();
    assert!(off * 100 < worn, "{off} of {worn} worn texels differ");
}

#[test]
fn an_open_section_has_no_preview_wear() {
    assert!(Editor::default().road_macro_image(64).is_none());
}

#[test]
fn a_track_with_a_pit_lane_still_gets_its_wear() {
    // With a pit lane the atlas also lays out the lane, and the lap's wear is still painted.
    let mut editor = Editor::default();
    editor
        .open(
            Document::from_track(stadium_spec(), ids(), FileMeta::default()),
            0,
        )
        .unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    assert!(editor.pit_scene().is_some());
    let image = editor.road_macro_image(64).unwrap();
    assert!(image.rgba().chunks(4).any(|p| p[0] < u8::MAX));
}
