//! Unit tests for the CC0 texture library, including its licence records.

use super::*;
use serde_json::Value;
use std::collections::BTreeSet;

/// The manifest's records.
fn records() -> Vec<Value> {
    serde_json::from_str(MANIFEST_JSON).expect("the manifest is JSON")
}

/// The text of `record`'s `key`, empty when missing.
fn field<'a>(record: &'a Value, key: &str) -> &'a str {
    record[key].as_str().unwrap_or_default()
}

#[test]
fn every_texture_decodes_square_and_opaque() {
    for texture in LibraryTexture::ALL {
        let image = texture.full();
        assert_eq!(image.width(), image.height(), "{texture:?}");
        assert!(image.rgba().chunks(4).all(|p| p[3] == 255), "{texture:?}");
    }
}

#[test]
fn every_file_has_a_cc0_record_with_its_source() {
    let records = records();
    for texture in LibraryTexture::ALL {
        let record = records
            .iter()
            .find(|r| field(r, "file") == texture.file_name())
            .unwrap_or_else(|| panic!("{texture:?} has no licence record"));
        assert_eq!(field(record, "licence"), REQUIRED_LICENCE, "{texture:?}");
        // The source must be named, linked over https, and the original identified.
        for key in [
            "name",
            "author",
            "source",
            "original",
            "original_md5",
            "retrieved",
        ] {
            assert!(!field(record, key).is_empty(), "{texture:?} lacks {key}");
        }
        assert!(
            field(record, "source_url").starts_with("https://"),
            "{texture:?}"
        );
    }
}

#[test]
fn the_manifest_and_the_folder_list_the_same_files() {
    // A file dropped into the folder without a record, or a record without its file,
    // fails here.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/textures");
    let on_disk: BTreeSet<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| {
            std::path::Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
        })
        .collect();
    let recorded: BTreeSet<String> = records()
        .iter()
        .map(|r| field(r, "file").to_owned())
        .collect();
    let used: BTreeSet<String> = LibraryTexture::ALL
        .iter()
        .map(|t| t.file_name().to_owned())
        .collect();
    assert_eq!(on_disk, recorded);
    assert_eq!(on_disk, used);
}

#[test]
fn the_square_is_the_asked_side_and_keeps_the_average_colour() {
    let full = LibraryTexture::Asphalt.full();
    let mean = |image: &Image, channel: usize| {
        let sum: u64 = image.rgba().chunks(4).map(|p| u64::from(p[channel])).sum();
        sum as f64 / (image.rgba().len() / 4) as f64
    };
    for side in [1, 7, 64, 500] {
        let small = LibraryTexture::Asphalt.square(side);
        assert_eq!((small.width(), small.height()), (side, side));
        assert!(
            (mean(&small, 0) - mean(&full, 0)).abs() < 2.0,
            "side {side}"
        );
    }
}

#[test]
fn a_larger_side_repeats_pixels_and_a_zero_side_is_one_pixel() {
    let big = LibraryTexture::Sand.square(2048);
    assert_eq!(big.width(), 2048);
    assert_eq!(&big.rgba()[..4], &big.rgba()[4..8], "pixel doubled");
    assert_eq!(LibraryTexture::Sand.square(0).width(), 1);
}

#[test]
fn the_grass_is_tinted_green_and_the_others_keep_their_scan_colour() {
    let mean = |image: &Image, channel: usize| {
        let sum: u64 = image.rgba().chunks(4).map(|p| u64::from(p[channel])).sum();
        sum as f32 / (image.rgba().len() / 4) as f32
    };
    // The grass's average lands near the target (a little under where pixels clip).
    let grass = LibraryTexture::Grass.full();
    for (channel, target) in GRASS_TARGET_MEAN.iter().enumerate() {
        assert!(
            (mean(&grass, channel) - target).abs() < 3.0,
            "channel {channel}"
        );
    }
    assert!(mean(&grass, 1) > mean(&grass, 0), "green leads red");
    assert!(mean(&grass, 1) > mean(&grass, 2), "green leads blue");
    // Asphalt has no target, so it is the scan as shipped.
    let raw = decode_png(LibraryTexture::Asphalt.bytes()).unwrap();
    assert_eq!(LibraryTexture::Asphalt.full(), raw);
}

#[test]
fn the_desert_textures_keep_their_scan_colour_and_are_dry_not_green() {
    let mean = |image: &Image, channel: usize| {
        let sum: u64 = image.rgba().chunks(4).map(|p| u64::from(p[channel])).sum();
        sum as f32 / (image.rgba().len() / 4) as f32
    };
    for texture in [LibraryTexture::DryDirt, LibraryTexture::Scrub] {
        let image = texture.full();
        // No target colour: the shipped scan, with red leading green and blue (tan).
        assert_eq!(texture.target_mean(), None, "{texture:?}");
        assert!(
            mean(&image, 0) > mean(&image, 1),
            "{texture:?} red over green"
        );
        assert!(
            mean(&image, 1) > mean(&image, 2),
            "{texture:?} green over blue"
        );
    }
}
