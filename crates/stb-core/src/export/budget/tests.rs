//! Unit tests for the texture budget.

use super::*;
use crate::export::DEFAULT_TEXTURE_SIDE;

#[test]
fn the_default_side_fits_the_default_budget() {
    assert!(texture_bytes(DEFAULT_TEXTURE_SIDE) <= DEFAULT_TEXTURE_BUDGET_BYTES);
}

#[test]
fn bigger_sides_take_more_bytes() {
    assert!(texture_bytes(1024) > texture_bytes(512));
}

#[test]
fn the_estimate_matches_the_real_textures() {
    // Every other kind's real DDS has the estimated size at a small side.
    let side = 16;
    for kind in SurfaceTexture::ALL {
        // The macros are made at sizes of their own (the land's only with a photo).
        if matches!(kind, SurfaceTexture::RoadMacro | SurfaceTexture::LandMacro) {
            continue;
        }
        let real = crate::export::encoded(kind, side).len();
        let made = kind.side_for(side);
        assert_eq!(dds_file_size(kind.format(), made, made), real, "{kind:?}");
    }
}

#[test]
fn a_side_that_fits_is_kept() {
    assert_eq!(fit_side(512, DEFAULT_TEXTURE_BUDGET_BYTES), 512);
}

#[test]
fn a_side_over_the_budget_is_halved_until_it_fits() {
    let fitted = fit_side(MAX_TEXTURE_SIDE, DEFAULT_TEXTURE_BUDGET_BYTES);
    assert!(fitted < MAX_TEXTURE_SIDE);
    assert!(texture_bytes(fitted) <= DEFAULT_TEXTURE_BUDGET_BYTES);
    // And one step up would not have fit.
    assert!(texture_bytes(fitted * 2) > DEFAULT_TEXTURE_BUDGET_BYTES);
}

#[test]
fn an_impossible_budget_stops_at_the_floor() {
    assert_eq!(fit_side(1024, 0), MIN_TEXTURE_SIDE);
}

#[test]
fn the_photos_extra_layers_are_always_counted() {
    // Three half-side colour maps and a quarter-of-the-macro mask, photo or not.
    let side = 512;
    let half = detail_side(side);
    let extras = 3 * dds_file_size(DdsFormat::Bc1, half, half) as u64;
    assert!(texture_bytes(side) >= extras);
    assert!(extras > 0);
}
