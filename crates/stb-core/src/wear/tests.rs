//! Unit tests for road wear along the racing line.

use super::*;
use crate::acdata::AiParams;
use crate::acdata::fast_lane_points;
use crate::track::{CentrelineSource, OvalSpec};

/// The default oval: 500 m straights into 150 m turns, which the AI brakes for.
fn oval() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

/// The red byte at lap distance `along_m`, `lateral_m` across, in `image`.
fn red(image: &Image, layout: &TextureLayout, along_m: f64, lateral_m: f64) -> u8 {
    let piece = (along_m / layout.atlas.piece_m) as usize;
    let uv = layout.atlas.uv(along_m, lateral_m, piece);
    let side = image.width() as usize;
    let (x, y) = (
        (uv[0] * side as f32) as usize,
        (uv[1] * side as f32) as usize,
    );
    image.rgba()[(y * side + x) * 4]
}

#[test]
fn wear_is_darker_braking_and_cornering_than_on_a_steady_straight() {
    // Driving the oval's centre: the straight's middle at full speed is lighter than
    // the turn and the braking zone before it; the road's edge is untouched.
    let road = oval();
    let layout = TextureLayout::new(road.frames(), road.length(), &[]).unwrap();
    let params = AiParams::default();
    let image = road_wear(&road, &road, &params, &layout, 2048).unwrap();
    // Places taken from the AI line itself: a point 40 m into a braking zone, one
    // mid-turn, and one 40 m clear of any load either way.
    let points = fast_lane_points(&road, &params).unwrap();
    let loads = point_loads(&points, &params);
    let window = (40.0 / params.spacing_m) as usize;
    let n = points.len();
    let at = |test: &dyn Fn(usize) -> bool| {
        let i = (0..n).find(|&i| test(i)).unwrap();
        f64::from(points[i].distance)
    };
    let quiet = |i: usize| (0..=2 * window).all(|k| loads[(i + n + k - window) % n].load == 0.0);
    let braking = red(
        &image,
        &layout,
        at(&|i| loads[i].braking == 1.0) + 40.0,
        0.0,
    );
    let turning = red(&image, &layout, at(&|i| loads[i].load == 1.0) + 40.0, 0.0);
    let cruising = red(&image, &layout, at(&quiet), 0.0);
    assert!(braking < cruising, "{braking} vs {cruising}");
    assert!(turning < cruising, "{turning} vs {cruising}");
    assert!(cruising < u8::MAX, "a faint band even on the straight");
    assert_eq!(red(&image, &layout, at(&quiet), 6.0), u8::MAX);
}

#[test]
fn bad_ai_settings_are_refused() {
    let road = oval();
    let layout = TextureLayout::new(road.frames(), road.length(), &[]).unwrap();
    let params = AiParams {
        braking: -1.0,
        ..AiParams::default()
    };
    assert_eq!(
        road_wear(&road, &road, &params, &layout, 64),
        Err(AiError::BadParams)
    );
}
