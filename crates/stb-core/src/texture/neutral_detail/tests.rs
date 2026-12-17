//! Unit tests for neutral details.

use super::*;

/// A 2 by 2 image of the given pixels.
fn four(pixels: [[u8; 3]; 4]) -> Image {
    let data = pixels
        .iter()
        .flat_map(|p| [p[0], p[1], p[2], 255])
        .collect();
    Image::new(2, 2, data).unwrap()
}

#[test]
fn the_result_is_grey_and_opaque() {
    let out = neutral(&four([
        [200, 20, 20],
        [20, 200, 20],
        [20, 20, 200],
        [90, 90, 90],
    ]));
    for p in out.rgba().chunks_exact(4) {
        assert_eq!(p[0], p[1]);
        assert_eq!(p[1], p[2]);
        assert_eq!(p[3], 255);
    }
}

#[test]
fn a_flat_image_gives_the_neutral_mean() {
    let out = neutral(&four([[60, 100, 40]; 4]));
    assert!(out.rgba().chunks_exact(4).all(|p| p[0] == 230));
}

#[test]
fn a_dark_and_a_bright_scan_give_the_same_detail() {
    let dark = neutral(&four([
        [10, 10, 10],
        [20, 20, 20],
        [10, 10, 10],
        [20, 20, 20],
    ]));
    let bright = neutral(&four([
        [100, 100, 100],
        [200, 200, 200],
        [100, 100, 100],
        [200, 200, 200],
    ]));
    for (a, b) in dark.rgba().iter().zip(bright.rgba()) {
        assert!(a.abs_diff(*b) <= 2);
    }
}

#[test]
fn brighter_pixels_stay_brighter_and_never_pass_white() {
    let out = neutral(&four([
        [10, 10, 10],
        [200, 200, 200],
        [10, 10, 10],
        [250, 250, 250],
    ]));
    let at = |i: usize| out.rgba()[i * 4];
    assert!(at(1) > at(0));
    assert!(at(3) >= at(1));
}

#[test]
fn the_average_stays_near_the_neutral_mean() {
    let out = neutral(&four([
        [80, 80, 80],
        [100, 100, 100],
        [120, 120, 120],
        [100, 100, 100],
    ]));
    let mean = out
        .rgba()
        .chunks_exact(4)
        .map(|p| f32::from(p[0]))
        .sum::<f32>()
        / 4.0;
    assert!((mean - NEUTRAL_MEAN).abs() < 6.0, "{mean}");
}
