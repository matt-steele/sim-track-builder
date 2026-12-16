//! Unit tests for the ground variation images.

use super::*;

/// A `side`-square opaque image: grey of `f(x, y)` in every colour channel.
fn grey(side: u32, f: impl Fn(u32, u32) -> u8) -> Image {
    let data = (0..side * side)
        .flat_map(|i| {
            let v = f(i % side, i / side);
            [v, v, v, 255]
        })
        .collect();
    Image::new(side, side, data).unwrap()
}

/// The standard deviation of the red channel of `image` after averaging `block`-pixel
/// squares: how much slow variation is left.
fn slow_spread(image: &Image, block: u32) -> f32 {
    let side = image.width();
    let means: Vec<f32> = (0..side / block)
        .flat_map(|by| (0..side / block).map(move |bx| (bx, by)))
        .map(|(bx, by)| {
            let mut sum = 0.0;
            for y in 0..block {
                for x in 0..block {
                    let i = (((by * block + y) * side + bx * block + x) * 4) as usize;
                    sum += f32::from(image.rgba()[i]);
                }
            }
            sum / (block * block) as f32
        })
        .collect();
    let mean = means.iter().sum::<f32>() / means.len() as f32;
    (means.iter().map(|m| (m - mean).powi(2)).sum::<f32>() / means.len() as f32).sqrt()
}

#[test]
fn blur_line_averages_the_window_and_wraps() {
    // A single spike spreads over three values and the total is kept, across the edge.
    let out = blur_line(&[9.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1);
    assert_eq!(out.len(), 6);
    assert!((out[0] - 3.0).abs() < 1e-5 && (out[1] - 3.0).abs() < 1e-5);
    assert!((out[5] - 3.0).abs() < 1e-5, "wraps to the last value");
    assert!((out.iter().sum::<f32>() - 9.0).abs() < 1e-4);
    // A radius wider than the line is cut down instead of reading past it.
    assert_eq!(blur_line(&[1.0, 1.0], 9), vec![1.0, 1.0]);
}

#[test]
fn blur_wrapped_keeps_a_flat_grid_flat() {
    let out = blur_wrapped(&[5.0; 12], (4, 3), 1);
    assert!(out.iter().all(|v| (v - 5.0).abs() < 1e-5));
}

#[test]
fn flatten_removes_slow_blotches_but_keeps_the_average_and_alpha() {
    // A slow 64 px wave of brightness, with a fine 2 px checker on top.
    let wave = |x: u32, y: u32| {
        let slow = ((x as f32 / 64.0 * std::f32::consts::TAU).sin() * 50.0) as i32;
        let fine = if (x + y).is_multiple_of(2) { 8 } else { -8 };
        (128 + slow + fine) as u8
    };
    let before = grey(64, wave);
    let after = flatten(&before);
    // The slow spread (8 px blocks) shrinks a lot; the mean and alpha are unchanged.
    assert!(slow_spread(&after, 8) < slow_spread(&before, 8) * 0.5);
    let mean = |i: &Image| {
        i.rgba()
            .chunks_exact(4)
            .map(|p| f32::from(p[0]))
            .sum::<f32>()
            / (64.0 * 64.0)
    };
    assert!((mean(&before) - mean(&after)).abs() < 3.0);
    assert!(after.rgba().chunks_exact(4).all(|p| p[3] == 255));
    // The fine checker is still there.
    assert_ne!(after.rgba()[0], after.rgba()[4]);
}

#[test]
fn flatten_leaves_a_flat_image_alone() {
    let flat_image = grey(16, |_, _| 120);
    assert_eq!(flatten(&flat_image), flat_image);
}

#[test]
fn drift_only_darkens_within_its_depth_and_is_opaque() {
    let img = drift(32);
    assert_eq!((img.width(), img.height()), (32, 32));
    let floor = (255.0 * (1.0 - DRIFT_DEPTH) * (1.0 - DRIFT_TINT)).floor() as u8 - 1;
    for p in img.rgba().chunks_exact(4) {
        assert_eq!(p[3], 255);
        assert!(p[1] >= floor, "green is the shade itself: {}", p[1]);
        assert!(p[0] >= floor && p[2] >= floor);
    }
}

#[test]
fn drift_varies_slowly_and_differently_in_every_corner() {
    // It is not a flat fill, and neighbouring pixels are close (a smooth macro).
    let img = drift(1024);
    let greens: Vec<u8> = img.rgba().chunks_exact(4).map(|p| p[1]).collect();
    assert!(greens.iter().max() > greens.iter().min());
    let steps = greens
        .windows(2)
        .map(|w| w[0].abs_diff(w[1]))
        .max()
        .unwrap();
    assert!(steps <= 12, "neighbours jump by {steps}");
}

#[test]
fn drift_clamps_a_zero_side_to_one_pixel() {
    assert_eq!(drift(0).width(), 1);
}
