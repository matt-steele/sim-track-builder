//! Unit tests for the preview's road wear.

use super::*;
use crate::editor::{Document, FileMeta};
use crate::export::ExportSpec;
use crate::kn5::read_kn5;
use crate::pit::test_support::{ids, stadium_spec};
use crate::texture::decode_dds;

/// Checks `editor`'s preview wear is its export's (exported as `id`): the road macro
/// decodes to the preview's image, to within the block compression's error.
fn assert_preview_is_export(editor: &Editor, id: &str) {
    let spec = ExportSpec {
        texture_side: 64,
        ..ExportSpec::new(id)
    };
    let built = editor.build_export(&spec).unwrap();
    let kn5 = read_kn5(built.files.get(&format!("{id}.kn5")).unwrap()).unwrap();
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
fn the_preview_wear_is_the_exports() {
    let mut editor = Editor::default();
    editor
        .open(
            Document::from_track(stadium_spec(), ids(), FileMeta::default()),
            0,
        )
        .unwrap();
    assert_preview_is_export(&editor, "stadium");
}

#[test]
fn a_point_to_point_track_previews_the_wear_it_exports() {
    // The CI hillclimb: an open road, worn along its open AI line (T-071).
    let text =
        include_str!("../../../../stb-validate/tests/fixtures/hillclimb-point-to-point.stbtrack");
    let mut editor = Editor::default();
    editor
        .open(crate::editor::open_file(text).unwrap(), 0)
        .unwrap();
    assert_preview_is_export(&editor, "hillclimb");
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

/// The stadium with a made-up photo covering it, on the site photo ground.
fn stadium_on_site_photo() -> Editor {
    // Left half dark green, right half pale tan, so a misplaced photo shows.
    let data = (0..32 * 32)
        .flat_map(|i| {
            if i % 32 < 16 {
                [40, 90, 40, 255]
            } else {
                [210, 190, 150, 255]
            }
        })
        .collect();
    let png =
        crate::texture::encode_png(&crate::texture::Image::new(32, 32, data).unwrap()).unwrap();
    let mut document = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let asset = crate::photo::ImageAsset::from_bytes("image/png", &png).unwrap();
    document.set_photo(asset, 1.0, None).unwrap();
    // Wide enough to cover the stadium.
    document.scale_photo(2000.0).unwrap();
    let mut editor = Editor::default();
    editor.open(document, 0).unwrap();
    editor
        .set_ground_material(crate::texture::GroundMaterial::SitePhoto, 0)
        .unwrap();
    editor
}

#[test]
fn the_preview_land_macro_is_the_exports() {
    let editor = stadium_on_site_photo();
    let spec = ExportSpec {
        texture_side: 64,
        ..ExportSpec::new("stadium")
    };
    let built = editor.build_export(&spec).unwrap();
    let kn5 = read_kn5(built.files.get("stadium.kn5").unwrap()).unwrap();
    let texture = kn5
        .textures
        .iter()
        .find(|t| t.name == "land_macro.dds")
        .unwrap();
    let (exported, _) = decode_dds(&texture.data).unwrap();
    let preview = editor.land_macro_image(64).unwrap().image;
    assert_eq!(
        (preview.width(), preview.height()),
        (exported.width(), exported.height())
    );
    // Same ground in the same pixels, to within block compression and the few
    // centimetres the export's thinned road can move the square.
    let off = preview
        .rgba()
        .iter()
        .zip(exported.rgba())
        .filter(|(a, b)| a.abs_diff(**b) > 40)
        .count();
    assert!(off * 50 < preview.rgba().len(), "{off} bytes differ");
}

#[test]
fn only_the_site_photo_ground_has_a_land_macro() {
    let mut editor = stadium_on_site_photo();
    assert!(editor.land_macro_image(64).is_some());
    editor
        .set_ground_material(crate::texture::GroundMaterial::Scrub, 10_000)
        .unwrap();
    assert!(editor.land_macro_image(64).is_none());
    assert!(Editor::default().land_macro_image(64).is_none());
}

#[test]
fn the_preview_land_mask_is_the_exports() {
    // The mask the preview draws the details by is the one the export writes (T-241).
    let editor = stadium_on_site_photo();
    let spec = ExportSpec {
        texture_side: 64,
        ..ExportSpec::new("stadium")
    };
    let built = editor.build_export(&spec).unwrap();
    let kn5 = read_kn5(built.files.get("stadium.kn5").unwrap()).unwrap();
    let texture = kn5
        .textures
        .iter()
        .find(|t| t.name == "land_mask.dds")
        .unwrap();
    let (exported, _) = decode_dds(&texture.data).unwrap();
    let preview = editor.land_macro_image(64).unwrap().mask;
    assert_eq!(
        (preview.width(), preview.height()),
        (exported.width(), exported.height())
    );
    // Same classes in the same pixels, to within block compression.
    let off = preview
        .rgba()
        .iter()
        .zip(exported.rgba())
        .filter(|(a, b)| a.abs_diff(**b) > 40)
        .count();
    assert!(off * 50 < preview.rgba().len(), "{off} bytes differ");
}
