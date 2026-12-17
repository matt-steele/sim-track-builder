//! Unit tests for the parent module.
use super::*;
use crate::kerb::{KerbBands, KerbProfile, KerbSpan};
use crate::layout::Layout;
use crate::pit::Side;
use crate::pit::test_support::{ROAD_WIDTH_M, stadium};
use crate::surface::FlatSurface;

/// A 1.5 m kerb on `side` of the stadium's first straight, from 100 m for 200 m.
fn kerbs(layout: &Layout, side: Side) -> KerbBands {
    KerbBands {
        spans: vec![KerbSpan {
            side,
            start_s: 100.0,
            length_m: 200.0,
            width_m: 1.5,
            height_m: 0.05,
            shape: KerbProfile::Flat.shape(),
        }],
        lap_m: layout.length_m,
        closed: layout.closed,
    }
}

/// The left edge of `layout` with `kerbs`.
fn edge<'a>(layout: &'a Layout, kerbs: &'a KerbBands) -> Edge<'a> {
    Edge {
        layout,
        surface: &FlatSurface,
        kerbs,
        side: Side::Left,
    }
}

#[test]
fn samples_move_out_by_the_kerb_beside_them() {
    // The first straight runs east along y = 0; left is north.
    let layout = stadium();
    let k = kerbs(&layout, Side::Left);
    let half = ROAD_WIDTH_M / 2.0;
    let samples = vec![(50.0, half), (200.0, half + 5.0), (350.0, half)];
    let moved = shift_past_kerbs(&edge(&layout, &k), samples.clone(), &[0, 2], &[50.0, 350.0]);
    // A knot between two stretches (here the middle sample) moves once, not twice.
    let shared = shift_past_kerbs(
        &edge(&layout, &k),
        samples.clone(),
        &[0, 1, 2],
        &[50.0, 200.0, 350.0],
    );
    assert_eq!(shared, moved);
    // Before and after the kerb nothing moves; mid-kerb the sample is 1.5 m further out.
    assert_eq!(moved[0], samples[0]);
    assert!((moved[1].0 - 200.0).abs() < 1e-6);
    assert!((moved[1].1 - (half + 6.5)).abs() < 1e-6);
    assert_eq!(moved[2], samples[2]);
}

#[test]
fn with_no_kerb_on_its_side_the_boundary_is_unchanged() {
    let layout = stadium();
    let k = kerbs(&layout, Side::Right);
    let samples = vec![(150.0, 9.0), (200.0, 12.0)];
    let same = shift_past_kerbs(
        &edge(&layout, &k),
        samples.clone(),
        &[0, 1],
        &[150.0, 200.0],
    );
    assert_eq!(same, samples);
}

#[test]
fn knot_distances_count_on_round_a_circuit() {
    let layout = stadium();
    let lap = layout.length_m;
    let k = KerbBands::default();
    // A start anchor near the end of the lap, a point past the line, an end a lap on.
    let along = unwrapped(&edge(&layout, &k), &[lap - 10.0, 5.0, lap + 20.0]);
    assert_eq!(along, vec![lap - 10.0, lap + 5.0, lap + 20.0]);
}

#[test]
fn a_sample_before_the_kerb_starts_stays_put() {
    let layout = stadium();
    let k = kerbs(&layout, Side::Left);
    let at = (90.0, ROAD_WIDTH_M / 2.0 + 3.0);
    assert_eq!(moved(&edge(&layout, &k), at, 90.0), at);
}
