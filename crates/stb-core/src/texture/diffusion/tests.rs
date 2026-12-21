//! Unit tests for the parent module.
use super::*;

/// The RGBA of pixel (`x`, `y`) of `image`.
fn pixel(image: &Image, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * image.width() + x) * 4) as usize;
    image.rgba()[i..i + 4].try_into().unwrap()
}

#[test]
fn textures_are_square_and_deterministic() {
    for make in [standoff, crash, crash_ad] {
        let image = make(64);
        assert_eq!((image.width(), image.height()), (64, 64));
        assert_eq!(make(64), image);
    }
}

#[test]
fn standoffs_are_red_blocks_with_clear_gaps() {
    let image = standoff(128);
    // 128 px over 2 m: a block's middle (0.3 m) and the gap's middle (0.8 m).
    let block = pixel(&image, 10, 20);
    let gap = pixel(&image, 51, 20);
    assert_eq!(block[3], 255);
    assert!(block[0] > block[1] * 3 && block[0] > block[2] * 3);
    assert_eq!(gap[3], 0);
}

#[test]
fn crash_layers_are_solid_grey_and_the_ad_is_coloured() {
    let (plain, ad) = (crash(128), crash_ad(128));
    assert!(plain.rgba().chunks(4).all(|p| p[3] == 255));
    // A plain crash block has no colour; the advertising surface has some on its sides
    // but none on its top, which is the texture's lower band.
    let colourful = |image: &Image, y: u32| {
        (0..image.width()).any(|x| {
            let p = pixel(image, x, y);
            p[0].abs_diff(p[2]) > 40
        })
    };
    assert!(!colourful(&plain, 20));
    assert!(colourful(&ad, 20));
    assert!(!colourful(&ad, 100));
}
