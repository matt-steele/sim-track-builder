//! Unit tests for the AI line writer and reader.

use super::*;
use crate::track::{CentrelineSource, OvalSpec};

/// The default oval's centreline.
fn line() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

#[test]
fn header_and_sizes_match_the_format() {
    // Version 7, the point count, then 20 + 72 bytes per point plus the count word.
    let bytes = write_fast_lane(&line(), &AiParams::default()).unwrap();
    let count = int_at(&bytes, 4).unwrap() as usize;
    assert_eq!(int_at(&bytes, 0), Some(7));
    assert_eq!((int_at(&bytes, 8), int_at(&bytes, 12)), (Some(0), Some(0)));
    assert_eq!(bytes.len(), 16 + count * 20 + 4 + count * 72);
    assert_eq!(count, (line().length() / 2.0).ceil() as usize);
}

#[test]
fn points_round_trip_and_follow_the_line() {
    // Reading back gives evenly spaced points with distances rising from 0 and unit headings.
    let bytes = write_fast_lane(&line(), &AiParams::default()).unwrap();
    let points = read_fast_lane(&bytes).unwrap();
    assert_eq!(points[0].distance, 0.0);
    assert!(points.windows(2).all(|w| w[1].distance > w[0].distance));
    assert!(
        points
            .iter()
            .all(|p| (p.forward.length() - 1.0).abs() < 1e-5)
    );
    assert!((f64::from(points[1].distance) - line().length() / points.len() as f64).abs() < 1e-3);
    // The first point is the start line, mid-straight at x = 250.
    assert!((points[0].position - Vec3::new(250.0, 0.0, 0.0)).length() < 1e-3);
    assert!(points.iter().all(|p| p.left == 7.0 && p.right == 7.0));
}

#[test]
fn straights_are_fast_and_turns_are_slower() {
    // A 1.5 km straight is long enough to reach top speed; the 150 m turns are grip limited (~40.6 m/s).
    let params = AiParams::default();
    let long = OvalSpec {
        straight_m: 1500.0,
        ..OvalSpec::default()
    }
    .centreline()
    .unwrap();
    let points = read_fast_lane(&write_fast_lane(&long, &params).unwrap()).unwrap();
    let fastest = points.iter().map(|p| p.speed).fold(0.0, f32::max);
    let slowest = points.iter().map(|p| p.speed).fold(f32::MAX, f32::min);
    assert!((f64::from(fastest) - params.max_speed).abs() < 1e-3);
    assert!((f64::from(slowest) - (9.81_f64 * 1.1 * 150.0).sqrt()).abs() < 0.5);
    // Corners show a finite radius near 150 m, and straights the stand-in value.
    assert!(points.iter().any(|p| (p.radius - 150.0).abs() < 1.0));
    assert!(points.iter().any(|p| p.radius == STRAIGHT_RADIUS_M as f32));
}

#[test]
fn braking_and_throttle_stay_in_range_and_never_overlap() {
    // Both are 0 to 1; a point is either braking or on the gas, not both.
    let points = read_fast_lane(&write_fast_lane(&line(), &AiParams::default()).unwrap()).unwrap();
    assert!(
        points
            .iter()
            .all(|p| (0.0..=1.0).contains(&p.gas) && (0.0..=1.0).contains(&p.brake))
    );
    assert!(points.iter().all(|p| p.gas == 0.0 || p.brake == 0.0));
    assert!(points.iter().any(|p| p.brake > 0.0) && points.iter().any(|p| p.gas > 0.0));
}

#[test]
fn lateral_g_has_the_sign_of_the_turn() {
    // Left ovals turn towards the side vector, so lateral g is positive in turns; right ovals the opposite.
    let g = |turn| {
        let oval = OvalSpec {
            turn,
            ..OvalSpec::default()
        }
        .centreline()
        .unwrap();
        let points =
            read_fast_lane(&write_fast_lane(&oval, &AiParams::default()).unwrap()).unwrap();
        points
            .iter()
            .map(|p| p.lateral_g)
            .fold(0.0_f32, |a, b| if b.abs() > a.abs() { b } else { a })
    };
    assert!(g(crate::track::Turn::Left) > 0.5);
    assert!(g(crate::track::Turn::Right) < -0.5);
}

#[test]
fn rejects_bad_params_and_files() {
    // Zero or NaN parameters, and files that are short, the wrong version, or inconsistent.
    let bad = AiParams {
        spacing_m: 0.0,
        ..AiParams::default()
    };
    assert_eq!(write_fast_lane(&line(), &bad), Err(AiError::BadParams));
    let nan = AiParams {
        max_speed: f64::NAN,
        ..AiParams::default()
    };
    assert_eq!(write_fast_lane(&line(), &nan), Err(AiError::BadParams));
    let good = write_fast_lane(&line(), &AiParams::default()).unwrap();
    assert_eq!(read_fast_lane(&good[..10]), Err(AiError::BadFile));
    assert_eq!(
        read_fast_lane(&good[..good.len() - 1]),
        Err(AiError::BadFile)
    );
    let mut other = good.clone();
    other[0] = 3;
    assert_eq!(read_fast_lane(&other), Err(AiError::BadFile));
    let mut mismatch = good.clone();
    let details = 16 + int_at(&good, 4).unwrap() as usize * 20;
    mismatch[details] ^= 1;
    assert_eq!(read_fast_lane(&mismatch), Err(AiError::BadFile));
    let mut negative = good.clone();
    negative[4..8].copy_from_slice(&(-1i32).to_le_bytes());
    assert_eq!(read_fast_lane(&negative), Err(AiError::BadFile));
    assert!(AiError::BadParams.to_string().contains("positive"));
    assert!(AiError::BadFile.to_string().contains("version 7"));
}

#[test]
fn trailing_bytes_are_ignored() {
    // Mugello's file has extra data after the details; the reader skips it.
    let mut bytes = write_fast_lane(&line(), &AiParams::default()).unwrap();
    let count = read_fast_lane(&bytes).unwrap().len();
    bytes.extend([7u8; 100]);
    assert_eq!(read_fast_lane(&bytes).unwrap().len(), count);
}

#[test]
fn straights_report_no_lateral_force() {
    // Phantom cornering on straights would show as non-zero lateral g where the radius is the stand-in.
    let points = read_fast_lane(&write_fast_lane(&line(), &AiParams::default()).unwrap()).unwrap();
    assert!(
        points
            .iter()
            .filter(|p| p.radius == STRAIGHT_RADIUS_M as f32)
            .all(|p| p.lateral_g == 0.0)
    );
    assert_eq!(lateral_g(1.0, 30.0, STRAIGHT_RADIUS_M), 0.0);
    assert!((lateral_g(-1.0, 10.0, 98.1) + 0.1039).abs() < 1e-3);
}

#[test]
fn a_huge_claimed_count_is_a_bad_file_not_an_overflow() {
    // The size arithmetic is checked, so i32::MAX points just fail the length test.
    let mut bytes = write_fast_lane(&line(), &AiParams::default()).unwrap();
    bytes[4..8].copy_from_slice(&i32::MAX.to_le_bytes());
    assert_eq!(read_fast_lane(&bytes), Err(AiError::BadFile));
}

#[test]
fn fast_lane_points_are_the_points_written() {
    // The points read back from the file are the ones fast_lane_points gives.
    let params = AiParams::default();
    let points = fast_lane_points(&line(), &params).unwrap();
    let read = read_fast_lane(&write_fast_lane(&line(), &params).unwrap()).unwrap();
    assert_eq!(points.len(), read.len());
    for (a, b) in points.iter().zip(&read) {
        assert!((a.speed - b.speed).abs() < 1e-4);
        assert!((a.position - b.position).length() < 1e-3);
    }
    // Bad parameters are refused the same way.
    let bad = AiParams {
        spacing_m: 0.0,
        ..params
    };
    assert_eq!(fast_lane_points(&line(), &bad), Err(AiError::BadParams));
}
