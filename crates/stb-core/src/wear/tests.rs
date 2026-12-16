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
fn wear_is_only_where_the_line_corners_brakes_or_accelerates_hard() {
    // Driving the oval's centre: mid-turn and 40 m into the braking zone before it the
    // road is darker; mid-straight at steady speed it is untouched, and so is the edge.
    let road = oval();
    let layout = TextureLayout::new(road.frames(), road.length(), &[]).unwrap();
    // A top speed of 55 m/s: the turns are taken at 40, so the straights have a cruise.
    let params = AiParams {
        max_speed: 55.0,
        ..AiParams::default()
    };
    let image = road_wear(&road, &road, &params, &layout, 2048).unwrap();
    // Places taken from the AI line itself.
    let points = fast_lane_points(&road, &params).unwrap();
    let loads = point_loads(&points, &params, false);
    let window = (40.0 / params.spacing_m) as usize;
    let n = points.len();
    let at = |test: &dyn Fn(usize) -> bool| {
        let i = (0..n).find(|&i| test(i)).unwrap();
        f64::from(points[i].distance)
    };
    let quiet = |i: usize| {
        (0..=2 * window).all(|k| {
            let l = &loads[(i + n + k - window) % n];
            l.cornering_g < 0.5 && l.braking_g < 0.5 && l.accel_g < 0.3
        })
    };
    let braking = red(
        &image,
        &layout,
        at(&|i| loads[i].braking_g > 0.85) + 40.0,
        0.0,
    );
    let turning = red(
        &image,
        &layout,
        at(&|i| loads[i].cornering_g > 1.05) + 40.0,
        0.0,
    );
    let cruising = red(&image, &layout, at(&quiet), 0.0);
    assert!(braking < u8::MAX, "braking leaves rubber: {braking}");
    assert!(turning < u8::MAX, "cornering leaves rubber: {turning}");
    assert_eq!(cruising, u8::MAX, "a steady straight stays clean");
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

/// A straight open road (a point-to-point track) `length` metres east, frames every 5 m.
fn open_straight(length: f64) -> Centreline {
    let frames = (0..=(length / 5.0) as usize)
        .map(|i| {
            let d = i as f64 * 5.0;
            crate::track::Frame::flat(
                crate::math::Vec3::new(d, 0.0, 0.0),
                crate::math::Vec3::new(1.0, 0.0, 0.0),
                d,
                5.0,
                5.0,
            )
        })
        .collect();
    Centreline::open(frames).unwrap()
}

#[test]
fn an_open_road_has_no_phantom_corner_at_its_ends() {
    // A straight run: nothing corners, so only the standing start's real acceleration
    // and the real braking to a stop at the end leave rubber; the middle cruises clean.
    let road = open_straight(600.0);
    let layout = TextureLayout::new(road.frames(), road.length(), &[]).unwrap();
    // A 30 m/s top speed, reached 90 m in, leaves a long cruise.
    let params = AiParams {
        max_speed: 30.0,
        ..AiParams::default()
    };
    let image = road_wear(&road, &road, &params, &layout, 1024).unwrap();
    assert!(red(&image, &layout, 20.0, 0.0) < u8::MAX, "driving off");
    assert_eq!(red(&image, &layout, 300.0, 0.0), u8::MAX, "cruising");
    assert!(red(&image, &layout, 580.0, 0.0) < u8::MAX, "stopping");
}

#[test]
fn rare_marks_can_be_switched_off() {
    // The oval's braking zones get streaks by default and none with the setting off.
    let road = oval();
    let layout = TextureLayout::new(road.frames(), road.length(), &[]).unwrap();
    let params = AiParams::default();
    let with = road_wear(&road, &road, &params, &layout, 1024).unwrap();
    let off = WearSettings { rare_marks: false };
    let without = road_wear_with(&road, &road, &params, &off, &layout, 1024).unwrap();
    assert!(WearSettings::default().rare_marks);
    assert_ne!(with, without, "the marks are in the image");
    // Taking the marks out leaves only lighter pixels: the marks only darken.
    let lighter = with.rgba().iter().zip(without.rgba()).all(|(a, b)| a <= b);
    assert!(lighter);
}
