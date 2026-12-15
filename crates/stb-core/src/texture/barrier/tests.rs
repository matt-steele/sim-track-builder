//! Unit tests for the parent module.
use super::*;

/// The RGBA of pixel (`x`, `y`) of `image`.
fn pixel(image: &Image, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * image.width() + x) * 4) as usize;
    image.rgba()[i..i + 4].try_into().unwrap()
}

/// The share of `image`'s pixels that are fully clear.
fn clear_share(image: &Image) -> f64 {
    let clear = image.rgba().chunks(4).filter(|p| p[3] == 0).count();
    clear as f64 / (image.rgba().len() / 4) as f64
}

#[test]
fn every_texture_is_square_and_deterministic() {
    for make in [concrete, tyres, armco, fence] {
        let image = make(64);
        assert_eq!((image.width(), image.height()), (64, 64));
        assert_eq!(make(64), image);
        // Sizes are clamped to at least one pixel.
        assert_eq!(make(0).width(), 1);
    }
}

#[test]
fn concrete_and_tyres_are_solid_and_their_greys_differ() {
    let (c, t) = (concrete(64), tyres(64));
    assert_eq!(clear_share(&c), 0.0);
    assert_eq!(clear_share(&t), 0.0);
    // Concrete is light, tyres dark.
    assert!(pixel(&c, 10, 10)[0] > 120);
    assert!(pixel(&t, 10, 10)[0] < 60);
}

#[test]
fn tyre_rows_are_dark_at_their_seams() {
    let t = tyres(256);
    // A seam between rows (every 32 px) is darker than a row's middle.
    assert!(pixel(&t, 5, 32)[0] < pixel(&t, 5, 48)[0]);
}

#[test]
fn armco_has_a_rail_a_post_and_clear_gaps() {
    let a = armco(100);
    // The rail across the top and the post at the left are solid; the rest is clear.
    assert_eq!(pixel(&a, 50, 2)[3], 255);
    assert_eq!(pixel(&a, 2, 60)[3], 255);
    assert_eq!(pixel(&a, 50, 60)[3], 0);
    assert!(clear_share(&a) > 0.5);
}

#[test]
fn fence_is_mostly_clear_mesh() {
    let f = fence(256);
    let share = clear_share(&f);
    assert!(share > 0.5 && share < 0.95, "{share}");
    // The top rail is solid.
    assert_eq!(pixel(&f, 128, 0)[3], 255);
}

#[test]
fn mix_moves_between_two_values() {
    assert_eq!(mix(10.0, 20.0, 0.0), 10.0);
    assert_eq!(mix(10.0, 20.0, 0.5), 15.0);
    assert_eq!(mix(10.0, 20.0, 1.0), 20.0);
}
