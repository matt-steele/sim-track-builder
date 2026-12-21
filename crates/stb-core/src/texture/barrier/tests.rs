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
fn tyre_wall_sides_are_dark_sheet_with_bolts_and_seams() {
    let t = tyres(512);
    // The side band is the top half: sheet is near-black, a bolt head (at 0.3 m along,
    // a fifth of the way down; 128 px a metre, 256 px of band) is light, a seam dark.
    let (bolt_x, bolt_y) = (38, 51);
    assert!(pixel(&t, bolt_x, bolt_y)[0] > 100);
    assert!(pixel(&t, bolt_x + 20, bolt_y)[0] < 40);
    assert!(pixel(&t, 0, 100)[0] < pixel(&t, 20, 100)[0]);
}

#[test]
fn tyre_wall_top_is_staggered_round_tyres_with_dark_holes() {
    let t = tyres(512);
    // The top band is the bottom half, 4 m along by 2 m across (128 px a metre along,
    // 128 px a metre across it). Row 0's first tyre is centred 0.333 m along and
    // 0.25 m across: its hole is dark and its tread, further out, lighter.
    let (cx, cy) = (43, 256 + 32);
    assert!(pixel(&t, cx + 25, cy)[0] > pixel(&t, cx, cy)[0] + 10);
    // Row 1 is shifted half a tyre: its tyre is centred 0.667 m along, 0.75 m across,
    // so straight below row 0's centre is a dark gap between tyres.
    assert!(pixel(&t, 85 + 25, 256 + 96)[0] > pixel(&t, cx, 256 + 96)[0] + 10);
}

#[test]
fn armco_is_three_ribbed_rails_a_post_and_clear_below() {
    // 120 px a repeat of 3 m: 40 px a metre, so a rail is 10 px and three are 30 px.
    let a = armco(120);
    // The rails are solid across, top to bottom; below them only the post shows.
    assert_eq!(pixel(&a, 60, 2)[3], 255);
    assert_eq!(pixel(&a, 60, 28)[3], 255);
    assert_eq!(pixel(&a, 60, 60)[3], 0);
    assert_eq!(pixel(&a, 1, 60)[3], 255);
    // Rails repeat and have ribs.
    assert!(pixel(&a, 60, 3)[0].abs_diff(pixel(&a, 60, 13)[0]) < 40);
    assert_ne!(pixel(&a, 60, 1), pixel(&a, 60, 4));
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
