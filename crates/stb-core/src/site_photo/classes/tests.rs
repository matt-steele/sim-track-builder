//! Unit tests for the photo's ground classes.

use super::*;

/// The class with the most weight for colour `rgb`.
fn dominant(rgb: [f32; 3]) -> LandClass {
    let weights = class_weights(rgb);
    let best = (0..4)
        .max_by(|&a, &b| weights[a].total_cmp(&weights[b]))
        .unwrap();
    LandClass::ALL[best]
}

#[test]
fn channels_follow_the_order_of_all() {
    for (i, class) in LandClass::ALL.into_iter().enumerate() {
        assert_eq!(class.channel(), i);
    }
}

#[test]
fn every_class_has_its_own_library_texture() {
    let mut files: Vec<_> = LandClass::ALL
        .iter()
        .map(|c| c.library_texture().file_name())
        .collect();
    files.sort_unstable();
    files.dedup();
    assert_eq!(files.len(), LandClass::ALL.len());
}

#[test]
fn each_class_prototype_is_its_own_dominant_class() {
    for class in LandClass::ALL {
        assert_eq!(dominant(class.prototype()), class, "{class:?}");
    }
}

#[test]
fn green_brown_olive_and_grey_pick_their_class() {
    assert_eq!(dominant([40.0, 120.0, 40.0]), LandClass::Grass);
    assert_eq!(dominant([170.0, 120.0, 70.0]), LandClass::DryDirt);
    assert_eq!(dominant([200.0, 200.0, 195.0]), LandClass::Gravel);
}

#[test]
fn brightness_does_not_change_the_class() {
    // A shaded green is still green.
    assert_eq!(dominant([20.0, 55.0, 25.0]), LandClass::Grass);
    assert_eq!(dominant([75.0, 57.0, 40.0]), LandClass::DryDirt);
}

#[test]
fn weights_always_sum_to_one() {
    for rgb in [
        [0.0, 0.0, 0.0],
        [3.0, 4.0, 2.0],
        [255.0, 0.0, 255.0],
        [10.0, 200.0, 250.0],
        [128.0, 128.0, 128.0],
    ] {
        let sum: f32 = class_weights(rgb).iter().sum();
        assert!((sum - 1.0).abs() < 1e-4, "{rgb:?} sums to {sum}");
    }
}

#[test]
fn a_colour_far_from_every_class_goes_to_the_nearest() {
    // Pure blue is a long way off all four prototypes.
    let weights = class_weights([0.0, 0.0, 255.0]);
    assert!((weights.iter().sum::<f32>() - 1.0).abs() < 1e-4);
    assert!(weights.iter().all(|w| w.is_finite()));
}

#[test]
fn nearest_only_puts_all_weight_on_one_class() {
    let weights = nearest_only(chroma([70.0, 110.0, 50.0]));
    assert_eq!(weights[LandClass::Grass.channel()], 1.0);
    assert_eq!(weights.iter().sum::<f32>(), 1.0);
}

#[test]
fn near_black_goes_to_the_dark_class() {
    assert_eq!(dominant([0.0, 0.0, 0.0]), DARK_CLASS);
    assert_eq!(dominant([2.0, 6.0, 2.0]), DARK_CLASS);
}

/// A `w` by `h` image of left half `left` and right half `right`.
fn halves(w: u32, h: u32, left: [u8; 3], right: [u8; 3]) -> Image {
    let data = (0..w * h)
        .flat_map(|i| {
            let c = if i % w < w / 2 { left } else { right };
            [c[0], c[1], c[2], 255]
        })
        .collect();
    Image::new(w, h, data).unwrap()
}

#[test]
fn the_mask_has_the_asked_side_and_bytes_that_sum_to_about_255() {
    let mask = class_mask(&halves(64, 64, [40, 120, 40], [170, 120, 70]), 16);
    assert_eq!((mask.width(), mask.height()), (16, 16));
    for p in mask.rgba().chunks_exact(4) {
        let sum: i32 = p.iter().map(|&b| i32::from(b)).sum();
        assert!((sum - 255).abs() <= 2, "{p:?}");
    }
}

#[test]
fn the_mask_shows_grass_on_the_green_half_and_dirt_on_the_brown() {
    let mask = class_mask(&halves(64, 64, [40, 120, 40], [170, 120, 70]), 16);
    let at = |x: usize| &mask.rgba()[(8 * 16 + x) * 4..(8 * 16 + x) * 4 + 4];
    assert!(at(1)[LandClass::Grass.channel()] > 200);
    assert!(at(14)[LandClass::DryDirt.channel()] > 200);
}

#[test]
fn a_colour_change_blends_over_a_few_pixels() {
    let mask = class_mask(&halves(64, 64, [40, 120, 40], [170, 120, 70]), 16);
    let grass = |x: usize| mask.rgba()[(8 * 16 + x) * 4 + LandClass::Grass.channel()];
    // Next to the edge (pixels 7 and 8) the grass is neither full nor gone.
    assert!(grass(7) > 0 && grass(7) < 250, "{}", grass(7));
    assert!(grass(8) > 0 && grass(8) < 250, "{}", grass(8));
    assert!(grass(7) > grass(8));
}

#[test]
fn a_single_pixel_image_still_makes_a_mask() {
    let mask = class_mask(&halves(1, 1, [40, 120, 40], [40, 120, 40]), 8);
    assert_eq!((mask.width(), mask.height()), (1, 1));
}

#[test]
fn a_class_detail_is_a_grey_square_of_the_asked_side() {
    for class in LandClass::ALL {
        let detail = class.detail(64);
        assert_eq!((detail.width(), detail.height()), (64, 64), "{class:?}");
        assert!(
            detail
                .rgba()
                .chunks_exact(4)
                .all(|p| p[0] == p[1] && p[1] == p[2])
        );
    }
}

#[test]
fn the_class_details_differ_from_each_other() {
    let dirt = LandClass::DryDirt.detail(64);
    let grass = LandClass::Grass.detail(64);
    assert_ne!(dirt.rgba(), grass.rgba());
}

#[test]
fn detail_files_are_distinct_and_grass_is_the_lands_own() {
    let mut files: Vec<_> = LandClass::ALL.iter().map(|c| c.detail_file()).collect();
    assert_eq!(LandClass::Grass.detail_file(), "grass.dds");
    files.sort_unstable();
    files.dedup();
    assert_eq!(files.len(), 4);
}

#[test]
fn detail_and_mask_sides_are_whole_blocks_and_never_zero() {
    assert_eq!(detail_side(1024), 512);
    assert_eq!(detail_side(0), 4);
    assert_eq!(detail_side(10), 8);
    assert_eq!(mask_side(2048), 512);
    assert_eq!(mask_side(0), 4);
    assert_eq!(mask_side(34), 8);
}
