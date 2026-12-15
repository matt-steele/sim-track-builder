//! Unit tests for the procedural textures.

use super::*;

#[test]
fn hash_is_deterministic_and_in_range() {
    // Same input, same output; always in 0..1; nearby inputs differ.
    assert_eq!(hash(3, 4, 5), hash(3, 4, 5));
    assert_ne!(hash(3, 4, 5), hash(4, 3, 5));
    for i in 0..200 {
        let h = hash(i, i * 7, 9);
        assert!((0.0..1.0).contains(&h));
    }
}

#[test]
fn noise_is_smooth_and_tiles() {
    // Value noise at 0 and at 1 is the same point (the lattice wraps), and stays in range.
    assert!((value_noise(0.0, 0.3, 8, 1) - value_noise(1.0 - 1e-6, 0.3, 8, 1)).abs() < 1e-3);
    for i in 0..100 {
        let n = fractal(i as f32 / 100.0, 0.37, 1);
        assert!((0.0..=1.0).contains(&n));
    }
}

#[test]
fn textures_are_square_opaque_and_deterministic() {
    // 64 pixels square, alpha 255 everywhere, the same every time.
    let road = asphalt(64);
    assert_eq!((road.width(), road.height()), (64, 64));
    assert!(road.rgba().chunks_exact(4).all(|p| p[3] == 255));
    assert_eq!(road, asphalt(64));
    assert_ne!(asphalt(64), grass(64));
}

#[test]
fn asphalt_is_grey_and_grass_is_green() {
    // Mean channel values: asphalt near-neutral and dark; grass greener than red or blue.
    let mean = |image: &Image| {
        let mut sums = [0u64; 3];
        for p in image.rgba().chunks_exact(4) {
            (0..3).for_each(|i| sums[i] += u64::from(p[i]));
        }
        let pixels = f64::from(image.width()) * f64::from(image.height());
        sums.map(|s| s as f64 / pixels)
    };
    let [r, g, b] = mean(&asphalt(64));
    assert!((r - g).abs() < 5.0 && (b - g).abs() < 5.0 && r < 120.0);
    let [r, g, b] = mean(&grass(64));
    assert!(g > r + 20.0 && g > b + 30.0);
}

#[test]
fn edges_match_so_the_texture_tiles() {
    // Pixels just inside opposite edges are close, as the noise wraps.
    let road = asphalt(128);
    let px = |x: u32, y: u32| i32::from(road.rgba()[((y * 128 + x) * 4) as usize]);
    for y in (0..128).step_by(16) {
        assert!((px(0, y) - px(127, y)).abs() < 25, "row {y}");
    }
}

#[test]
fn the_kerb_texture_is_red_then_white_along_it() {
    // The top half (first along the kerb) is red, the bottom half white.
    let image = kerb(32);
    let px = |x: usize, y: usize| {
        let i = (y * 32 + x) * 4;
        [image.rgba()[i], image.rgba()[i + 1], image.rgba()[i + 2]]
    };
    let red = px(10, 5);
    assert!(red[0] > 150 && red[1] < 80, "{red:?}");
    let white = px(10, 25);
    assert!(white.iter().all(|&c| c > 190), "{white:?}");
    assert_eq!(kerb(32), image);
}

#[test]
fn size_zero_is_clamped_instead_of_panicking() {
    // A zero size gives a 1x1 texture.
    assert_eq!((asphalt(0).width(), grass(0).height()), (1, 1));
}

#[test]
fn off_track_textures_differ_from_each_other_and_the_road() {
    // Each has its own colour, so the edges of areas show in the sim.
    let mean = |image: &Image| {
        let px = image.rgba();
        let n = (px.len() / 4) as f64;
        [0, 1, 2].map(|c| {
            px.iter()
                .skip(c)
                .step_by(4)
                .map(|&v| f64::from(v))
                .sum::<f64>()
                / n
        })
    };
    let (road, run, grav, sandy) = (asphalt(32), runoff(32), gravel(32), sand(32));
    assert!(mean(&run)[0] > mean(&road)[0] + 10.0);
    assert!(mean(&grav)[0] > mean(&grav)[2] + 30.0);
    assert!(mean(&sandy)[0] > mean(&grav)[0]);
    assert_eq!(gravel(32), grav);
    assert_eq!(tinted(4, 1, [10.0; 3], [0.0; 3]).rgba()[0], 10);
}
