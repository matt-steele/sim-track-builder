//! Unit tests for the parent module.
use super::*;

/// The alpha of `image`'s pixel `(x, y)`.
fn alpha(image: &Image, x: u32, y: u32) -> u8 {
    image.rgba()[((y * image.width() + x) * 4 + 3) as usize]
}

#[test]
fn cells_tile_the_atlas_in_species_order() {
    assert_eq!(tree_cell(TreeSpecies::Broadleaf), (0.0, 0.0, 0.5));
    assert_eq!(tree_cell(TreeSpecies::Cypress), (0.5, 0.0, 0.5));
    assert_eq!(tree_cell(TreeSpecies::Pine), (0.0, 0.5, 0.5));
    assert_eq!(tree_cell(TreeSpecies::Shrub), (0.5, 0.5, 0.5));
}

#[test]
fn every_card_has_leaves_a_clear_border_and_no_dark_halo() {
    let size = 128;
    let atlas = tree_atlas(size);
    assert_eq!((atlas.width(), atlas.height()), (size, size));
    for species in TreeSpecies::ALL {
        let (left, top, share) = tree_cell(species);
        let (px, py, cell) = (
            (left * 128.0) as u32,
            (top * 128.0) as u32,
            (share * 128.0) as u32,
        );
        // Some of the card is solid, some clear.
        let solid = (0..cell)
            .flat_map(|j| (0..cell).map(move |i| (i, j)))
            .filter(|&(i, j)| alpha(&atlas, px + i, py + j) == 255)
            .count();
        assert!(solid > (cell * cell / 10) as usize, "{species:?}: {solid}");
        assert!(
            solid < (cell * cell * 9 / 10) as usize,
            "{species:?}: {solid}"
        );
        // The cell's corners are clear, and keep the leaf colour, not black.
        assert_eq!(alpha(&atlas, px, py), 0);
        let at = ((py * size + px) * 4) as usize;
        assert!(atlas.rgba()[at + 1] > 30, "{species:?}");
    }
}

#[test]
fn the_atlas_is_deterministic_and_clamped() {
    assert_eq!(tree_atlas(64), tree_atlas(64));
    assert_eq!(tree_atlas(65).width(), 64);
    assert_eq!(tree_atlas(0).width(), TREE_ATLAS_CELLS);
}

#[test]
fn crowns_have_their_species_shapes() {
    // A cypress is narrow, a shrub wide and low, a pine bare at the foot.
    let widest = |s| {
        (0..100)
            .map(|k| crown_half_width(s, k as f32 / 100.0))
            .fold(0.0, f32::max)
    };
    assert!(widest(TreeSpecies::Shrub) > 0.9);
    assert_eq!(crown_half_width(TreeSpecies::Pine, 0.1), 0.0);
    assert!(
        crown_half_width(TreeSpecies::Cypress, 0.9) < crown_half_width(TreeSpecies::Broadleaf, 0.6)
    );
    assert_eq!(crown_half_width(TreeSpecies::Shrub, 0.95), 0.0);
    for s in TreeSpecies::ALL {
        let (top, half) = trunk(s);
        assert!(top > 0.0 && half > 0.0);
        assert!(leaf_colour(s)[1] > leaf_colour(s)[0], "{s:?} is green");
    }
}

#[test]
fn card_pixels_are_bark_leaf_or_clear() {
    // The trunk's foot is bark, far outside is clear.
    let bark = card_pixel(TreeSpecies::Pine, 0.0, 0.05, (0.1, 0.9));
    assert_eq!(bark[3], OPAQUE);
    assert!(bark[0] > bark[1], "bark is brown");
    assert_eq!(
        card_pixel(TreeSpecies::Broadleaf, 0.99, 0.05, (0.2, 0.2))[3],
        CLEAR
    );
}
