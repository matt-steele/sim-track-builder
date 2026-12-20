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
fn tyres_are_round_with_dark_holes_and_stagger_row_to_row() {
    let t = tyres(256);
    // Row 0's first tyre is centred at (43, 32) (85 px a tyre, 64 px a row): its
    // hole is dark and its tread, further out, is lighter.
    assert!(pixel(&t, 43 + 28, 32)[0] > pixel(&t, 43, 32)[0]);
    // Row 1 is shifted half a tyre: its tyre is centred at (85, 96), and the spot
    // straight below row 0's centre, (43, 96), is a dark gap between tyres.
    assert!(pixel(&t, 85 + 28, 96)[0] > pixel(&t, 43, 96)[0]);
    assert!(pixel(&t, 43, 96)[0] < 10);
}

#[test]
fn armco_is_solid_rails_with_no_gaps_and_no_posts() {
    // 80 px is eight rails of 10 px.
    let a = armco(80);
    // Every pixel is opaque, down the whole height and across.
    assert_eq!(clear_share(&a), 0.0);
    // Rails repeat: the same row a rail lower is the same grey, anywhere across.
    assert_eq!(pixel(&a, 3, 2), pixel(&a, 70, 12));
    // The W profile varies within a rail.
    assert_ne!(pixel(&a, 3, 1), pixel(&a, 3, 3));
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
