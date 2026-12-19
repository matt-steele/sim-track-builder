//! Unit tests for `ideal_line.ai`.

use super::*;

/// A point at `x` along the x axis going `speed` m/s.
fn point(x: f64, speed: f32) -> AiPoint {
    AiPoint {
        position: Vec3::new(x, 0.0, 0.0),
        distance: x as f32,
        speed,
        gas: 0.5,
        brake: 0.0,
        lateral_g: 0.0,
        radius: 100.0,
        left: 4.0,
        right: 3.0,
        forward: Vec3::new(1.0, 0.0, 0.0),
    }
}

/// Points every 10 m from 0 to 90 m at 10 m/s.
fn line() -> Vec<AiPoint> {
    (0..10).map(|i| point(f64::from(i) * 10.0, 10.0)).collect()
}

/// The `f32` in slot `slot` of record `i`.
fn slot(bytes: &[u8], i: usize, slot: usize) -> f32 {
    let at = 12 + i * 64 + slot * 4;
    f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn nearest_finds_the_closest_point() {
    assert_eq!(nearest(&line(), Vec3::new(41.0, 0.0, 2.0)), 4);
}

#[test]
fn an_open_stretch_runs_from_start_to_finish() {
    let s = ideal_stretch(
        &line(),
        Vec3::new(20.0, 0.0, 0.0),
        Some(Vec3::new(70.0, 0.0, 0.0)),
    )
    .unwrap();
    assert_eq!(s.len(), 6);
    assert_eq!(s[0].position.x, 20.0);
    assert_eq!(s[5].position.x, 70.0);
}

#[test]
fn a_start_gate_ahead_of_a_point_begins_the_line_at_the_next_point() {
    // The gate at x = 21 is nearest the point at 20 but ahead of it.
    let s = ideal_stretch(&line(), Vec3::new(21.0, 0.0, 0.0), None).unwrap();
    assert_eq!(s[0].position.x, 30.0);
    // A gate behind its nearest point keeps that point.
    let s = ideal_stretch(&line(), Vec3::new(29.0, 0.0, 0.0), None).unwrap();
    assert_eq!(s[0].position.x, 30.0);
}

#[test]
fn at_or_past_keeps_the_last_point() {
    let pts = line();
    let last = pts.len() - 1;
    assert_eq!(at_or_past(&pts, last, Vec3::new(1e6, 0.0, 0.0)), last);
}

#[test]
fn a_lap_is_turned_round_to_start_on_the_timing_line() {
    let s = ideal_stretch(&line(), Vec3::new(30.0, 0.0, 0.0), None).unwrap();
    assert_eq!(s.len(), 10);
    assert_eq!(s[0].position.x, 30.0);
    assert_eq!(s[9].position.x, 20.0);
}

#[test]
fn a_finish_before_the_start_is_refused() {
    let back = ideal_stretch(
        &line(),
        Vec3::new(70.0, 0.0, 0.0),
        Some(Vec3::new(20.0, 0.0, 0.0)),
    );
    assert_eq!(back, Err(AiError::BadParams));
    assert_eq!(
        ideal_stretch(&[], Vec3::new(0.0, 0.0, 0.0), None),
        Err(AiError::BadParams)
    );
}

#[test]
fn lap_time_adds_each_step_at_its_speed_with_a_floor() {
    assert_eq!(lap_time_ms(&line()), 9000);
    // A standing start counts at the floor speed, not forever.
    let start = [point(0.0, 0.0), point(5.0, 10.0)];
    assert_eq!(lap_time_ms(&start), 5000);
}

#[test]
fn records_carry_the_mugello_layout_and_sentinels() {
    let bytes = write_ideal_line(&line()).unwrap();
    assert_eq!(bytes.len(), 12 + 10 * 64);
    assert_eq!(&bytes[..12], [3, 0, 0, 0, 10, 0, 0, 0, 0x28, 0x23, 0, 0]);
    // Inner records: position, speed, gas, radius, left edge, direction, normal, length.
    assert_eq!(slot(&bytes, 1, 0), 10.0);
    assert_eq!(slot(&bytes, 1, 4), 10.0);
    assert_eq!(slot(&bytes, 1, 5), 0.5);
    assert_eq!(slot(&bytes, 1, 7), 100.0);
    assert_eq!(slot(&bytes, 1, 8), 4.0);
    assert_eq!(slot(&bytes, 1, 11), -1.0);
    assert_eq!(slot(&bytes, 1, 13), 1.0);
    assert_eq!(slot(&bytes, 1, 15), 10.0);
    // The ends carry the sentinels, and the last has no length.
    for end in [0, 9] {
        assert_eq!(slot(&bytes, end, 4), SENTINEL_SPEED);
        assert_eq!(slot(&bytes, end, 7), SENTINEL_RADIUS);
    }
    assert_eq!(slot(&bytes, 9, 15), 0.0);
}

#[test]
fn too_few_points_are_refused() {
    assert_eq!(write_ideal_line(&line()[..1]), Err(AiError::BadParams));
}

#[test]
fn a_switchback_near_the_finish_does_not_cut_the_run_short() {
    // Out along z = 0 to x = 90, then back along z = 3: the outbound point at x = 10 is
    // nearer the finish than the return leg's, but comes before the start.
    let out = (0..10).map(|i| point(f64::from(i) * 10.0, 10.0));
    let back = (0..10).rev().map(|i| {
        let mut p = point(f64::from(i) * 10.0, 10.0);
        p.position.z = 3.0;
        p
    });
    let hairpin: Vec<AiPoint> = out.chain(back).collect();
    let s = ideal_stretch(
        &hairpin,
        Vec3::new(20.0, 0.0, 0.0),
        Some(Vec3::new(10.0, 0.0, 1.4)),
    )
    .unwrap();
    assert_eq!(s.len(), 17);
    assert_eq!(s.last().unwrap().position.z, 3.0);
}
