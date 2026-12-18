//! Golden tests for the track's ground material (T-216) on Cholla Ridge, the desert
//! track it was made for (the background photo left out of the fixture): every material
//! exports, passes the validator with the warnings the lawn gives, and stays the same
//! size, so the texture budget (T-201) holds whichever ground a track picks. The site
//! photo (T-218) is the exception that adds its own colour map, checked here with a
//! made-up photo (never a real aerial) at the app's default texture side.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{
    DEFAULT_TEXTURE_BUDGET_BYTES, DEFAULT_TEXTURE_SIDE, ExportSpec, fit_side, write_files,
};
use stb_core::photo::ImageAsset;
use stb_core::site_photo::{detail_side, macro_side, mask_side};
use stb_core::texture::{DdsFormat, GroundMaterial, Image, dds_file_size, encode_png};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{PIT_EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

/// Cholla Ridge as saved, without its photo.
const CHOLLA: &str = include_str!("fixtures/cholla-pit-circuit.stbtrack");

/// Side of the made-up photo, pixels.
const PHOTO_SIDE: u32 = 256;
/// The texture side the budget test exports at: the app's default, where the land's
/// photo macro is 1,024 px. (At 1,024 px the textures of the lawn alone already reach
/// the validator's 40 MiB: the trees, walls and kerbs add to what the estimate counts.)
const BUDGET_SIDE: u32 = DEFAULT_TEXTURE_SIDE;

/// A made-up photo: soft diagonal bands of dusty tan and sage, nothing copyrighted.
fn synthetic_photo() -> ImageAsset {
    let mut data = Vec::new();
    for y in 0..PHOTO_SIDE {
        for x in 0..PHOTO_SIDE {
            let band = ((x + y) / 16) % 2 == 0;
            data.extend(if band {
                [196, 170, 128, 255]
            } else {
                [120, 138, 98, 255]
            });
        }
    }
    let image = Image::new(PHOTO_SIDE, PHOTO_SIDE, data).unwrap();
    ImageAsset::from_bytes("image/png", &encode_png(&image).unwrap()).unwrap()
}

/// Cholla Ridge with `photo` as its background photo (when given), `ground` chosen and
/// exported at `side` pixels, validated against the lawn's warnings; returns the size
/// of the exported `.kn5` in bytes.
fn export_with(ground: GroundMaterial, photo: Option<ImageAsset>, side: u32) -> u64 {
    // Step 1: open the track, add the photo, choose the ground and export it.
    let mut editor = Editor::default();
    let mut document = open_file(CHOLLA).unwrap();
    if let Some(image) = photo {
        document.set_photo(image, 1.0, None).unwrap();
    }
    editor.open(document, 0).unwrap();
    editor.set_ground_material(ground, 0).unwrap();
    let mut spec = ExportSpec::new("cholla");
    spec.texture_side = side;
    let built = editor.build_export(&spec).unwrap();
    // Step 2: write it, validate it and measure the model.
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert_warnings(&validate(&folder), &PIT_EXPORT_WARNINGS);
    std::fs::metadata(folder.join("cholla.kn5")).unwrap().len()
}

/// Cholla Ridge on a library `ground` with no photo, exported small.
fn export_on(ground: GroundMaterial) -> u64 {
    export_with(ground, None, TEXTURE_SIDE)
}

/// Most the exports of two library grounds may differ by: tarmac's longer mesh names and
/// its extra `surfaces.ini` section.
const NAMING_SLACK_BYTES: u64 = 1024;

#[test]
fn every_library_ground_exports_clean_and_at_the_same_size() {
    let sizes: Vec<u64> = GroundMaterial::ALL
        .into_iter()
        .filter(|m| !m.needs_photo())
        .map(export_on)
        .collect();
    // Textures are the same size; tarmac only names its land and its surface differently.
    let spread = sizes.iter().max().unwrap() - sizes.iter().min().unwrap();
    assert!(spread <= NAMING_SLACK_BYTES, "{sizes:?}");
}

#[test]
fn the_site_photo_exports_clean_inside_the_budget_on_cholla() {
    // The budget keeps the default side with the photo's bigger land macro...
    assert_eq!(
        fit_side(BUDGET_SIDE, DEFAULT_TEXTURE_BUDGET_BYTES),
        BUDGET_SIDE
    );
    // ...the export passes the validator, textures check included (it warns over the
    // budget), the photo's macro is the same size as the lawn's colour drift (T-235), and
    // what it adds is its class mask and three extra detail layers (T-241), which the
    // budget counts for every export, so the photo never pushes one over.
    let lawn = export_with(GroundMaterial::Lawn, None, BUDGET_SIDE);
    let photo = export_with(
        GroundMaterial::SitePhoto,
        Some(synthetic_photo()),
        BUDGET_SIDE,
    );
    let counted = 3 * dds_file_size(
        DdsFormat::Bc1,
        detail_side(BUDGET_SIDE),
        detail_side(BUDGET_SIDE),
    ) + dds_file_size(
        DdsFormat::Bc3,
        mask_side(macro_side(BUDGET_SIDE)),
        mask_side(macro_side(BUDGET_SIDE)),
    );
    assert!(photo > lawn);
    assert!(
        photo - lawn <= counted as u64,
        "{} over {counted}",
        photo - lawn
    );
}

#[test]
fn the_choice_survives_save_and_open_on_cholla() {
    let mut editor = Editor::default();
    editor.open(open_file(CHOLLA).unwrap(), 0).unwrap();
    editor
        .set_ground_material(GroundMaterial::DryDirt, 0)
        .unwrap();
    let text = editor
        .document()
        .to_file_text("cholla", "2026-12-16T00:00:00Z");
    let reopened = open_file(&text).unwrap();
    assert_eq!(reopened.ground_material(), GroundMaterial::DryDirt);
}
