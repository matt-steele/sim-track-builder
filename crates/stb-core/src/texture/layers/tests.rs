//! Unit tests for the parent module.
use super::*;

/// The RGBA of pixel (`x`, `y`) of `image`.
fn pixel(image: &Image, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * image.width() + x) as usize) * RGBA;
    let p = &image.rgba()[i..i + RGBA];
    [p[0], p[1], p[2], p[3]]
}

/// A `side`-square image whose brightness ramps up along X, in whole steps.
fn ramp_x(side: u32) -> Image {
    let data = (0..side * side)
        .flat_map(|i| {
            let v = ((i % side) * 40) as u8;
            [v, v, v, u8::MAX]
        })
        .collect();
    Image::new(side, side, data).unwrap()
}

#[test]
fn flat_fills_every_pixel_and_clamps_its_side() {
    // Every pixel is the fill; a zero side becomes one pixel.
    let img = flat(4, [1, 2, 3, 4]);
    assert_eq!((img.width(), img.height()), (4, 4));
    assert!(img.rgba().chunks_exact(RGBA).all(|p| p == [1, 2, 3, 4]));
    assert_eq!(flat(0, [0; 4]).width(), 1);
    assert_eq!(flat(MAX_SIDE + 1, [0; 4]).width(), MAX_SIDE);
}

#[test]
fn grain_is_near_white_opaque_and_varied() {
    // Values stay between the grain's dark and light greys, and are not all equal.
    let img = grain(32);
    let greys: Vec<u8> = img.rgba().chunks_exact(RGBA).map(|p| p[0]).collect();
    assert!(
        img.rgba()
            .chunks_exact(RGBA)
            .all(|p| p[0] == p[1] && p[1] == p[2] && p[3] == 255)
    );
    assert!(
        greys
            .iter()
            .all(|g| f32::from(*g) >= GRAIN_DARK && f32::from(*g) <= GRAIN_LIGHT)
    );
    assert!(greys.iter().any(|g| *g != greys[0]));
    assert_eq!(grain(0).width(), 1);
}

#[test]
fn heights_are_luma_from_zero_to_one() {
    // Black is 0, white is 1, pure green is its luma weight.
    let img = Image::new(3, 1, vec![0, 0, 0, 255, 255, 255, 255, 255, 0, 255, 0, 255]).unwrap();
    let h = heights(&img);
    assert_eq!(h[0], 0.0);
    assert!((h[1] - 1.0).abs() < 1e-5);
    assert!((h[2] - LUMA[1]).abs() < 1e-5);
}

#[test]
fn a_flat_image_gives_a_flat_normal_map() {
    // No slope anywhere: every texel is the flat normal.
    let map = normal_map(&flat(4, [90, 90, 90, 255]), 4.0);
    assert!(map.rgba().chunks_exact(RGBA).all(|p| p == FLAT_NORMAL));
}

#[test]
fn a_slope_leans_the_normal_against_it() {
    // Brightness rising along X leans X negative; Y stays flat; Z still points out.
    let map = normal_map(&ramp_x(6), 4.0);
    let p = pixel(&map, 2, 2);
    assert!(p[0] < NORMAL_ZERO);
    assert_eq!(p[1], NORMAL_ZERO);
    assert!(p[2] > NORMAL_ZERO);
    // At the wrapping edge the ramp falls back to 0, so the lean flips.
    assert!(pixel(&map, 0, 2)[0] > NORMAL_ZERO);
}

#[test]
fn with_alpha_keeps_colour_and_sets_alpha() {
    // Colour channels stay; alpha is replaced.
    let img = with_alpha(&flat(2, [10, 20, 30, 255]), 128);
    assert!(
        img.rgba()
            .chunks_exact(RGBA)
            .all(|p| p == [10, 20, 30, 128])
    );
}
