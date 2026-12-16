//! Unit tests for the parent module.
use super::*;
use crate::pit::PitPart;

/// A straight row of `n` points 1 m apart, each `half` wide.
fn row(n: usize, half: f64) -> Vec<Raw> {
    (0..n)
        .map(|i| Raw {
            at: (i as f64, 0.0),
            half_width: half,
            part: PitPart::Entry,
        })
        .collect()
}

#[test]
fn distances_run_from_either_end() {
    let raw = row(4, 5.0);
    assert_eq!(from_start(&raw), vec![0.0, 1.0, 2.0, 3.0]);
    assert_eq!(from_end(&raw), vec![3.0, 2.0, 1.0, 0.0]);
}

#[test]
fn a_blend_keeps_opening_until_the_flare_is_spent() {
    // A 10 m flare with the blend starting 4 m from the merge: rows 4 m onwards
    // are narrower than the road until 10 m, then full.
    let mut raw = row(12, 5.0);
    narrow_by_flare(&mut raw, 4..12, |i| i as f64, (10.0, 5.0), 1.0);
    assert!(raw[4].half_width < raw[8].half_width);
    assert!(raw[8].half_width < 5.0);
    assert_eq!(raw[10].half_width, 5.0);
    assert_eq!(raw[11].half_width, 5.0);
    // Rows outside the range are untouched.
    assert_eq!(raw[3].half_width, 5.0);
}

#[test]
fn no_flare_or_no_width_changes_nothing() {
    let mut raw = row(5, 5.0);
    narrow_by_flare(&mut raw, 0..5, |i| i as f64, (0.0, 5.0), 1.0);
    narrow_by_flare(&mut raw, 0..5, |i| i as f64, (10.0, 0.0), 1.0);
    assert!(raw.iter().all(|r| r.half_width == 5.0));
}

#[test]
fn a_flare_longer_than_the_blend_is_finished_by_its_far_end() {
    // A 100 m flare on a blend that ends 20 m from the merge still meets full width.
    let mut raw = row(21, 5.0);
    narrow_by_flare(&mut raw, 5..21, |i| i as f64, (100.0, 5.0), 1.0);
    assert!(raw[5].half_width < 5.0);
    assert!((raw[20].half_width - 5.0).abs() < 1e-9);
    assert!(
        raw[5..]
            .windows(2)
            .all(|w| w[0].half_width <= w[1].half_width)
    );
}

#[test]
fn the_lane_opens_on_its_far_side_only() {
    // A row along +x opening to the left (far_sign 1): the centre only ever shifts
    // left (+y), by the width gained, so the near edge is not pulled onto the track.
    let mut raw = row(21, 4.0);
    narrow_by_flare(&mut raw, 2..21, |i| i as f64, (30.0, 4.0), 1.0);
    assert!(raw.iter().all(|r| r.at.1 >= 0.0));
    assert!(raw[10].at.1 > 0.0);
    // The first row keeps its place, and at the far end the lane meets its path unshifted.
    assert!(raw[2].at.1.abs() < 1e-9);
    assert!(raw[20].at.1.abs() < 1e-9);
    // Mirrored, it opens to the right.
    let mut mirrored = row(21, 4.0);
    narrow_by_flare(&mut mirrored, 2..21, |i| i as f64, (30.0, 4.0), -1.0);
    assert!(mirrored[10].at.1 < 0.0);
}
