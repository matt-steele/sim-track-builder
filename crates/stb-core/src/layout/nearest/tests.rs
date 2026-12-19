//! Unit tests for the nearest-sample grid: it must agree with a straight scan
//! everywhere, ties and far-away points included.

use super::{MAX_CELLS, MIN_CELL_M, NearestCache, SampleGrid, bounds};
use crate::layout::{Layout, LayoutSample, Pose};

/// The straight scan the grid replaces: the first sample at the smallest squared distance.
fn scan(samples: &[LayoutSample], x: f64, y: f64) -> usize {
    let distance = |i: &usize| {
        let p = samples[*i].pose;
        (x - p.x).powi(2) + (y - p.y).powi(2)
    };
    (0..samples.len())
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .unwrap()
}

/// A sample at plan `(x, y)` heading east.
fn at(x: f64, y: f64) -> LayoutSample {
    LayoutSample {
        s: 0.0,
        pose: Pose { x, y, heading: 0.0 },
        curvature: 0.0,
        half_width: 5.0,
        trim_left: 0.0,
        trim_right: 0.0,
        element: 0,
    }
}

/// A closed circuit of two straights and two hairpins (a stadium).
fn circuit() -> Layout {
    crate::pit::test_support::stadium()
}

/// A small deterministic generator (64-bit LCG) for spread-out test points.
fn points(count: usize, spread: f64) -> Vec<(f64, f64)> {
    let mut state: u64 = 0x5eed;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    (0..count)
        .map(|_| ((next() - 0.3) * spread, (next() - 0.3) * spread))
        .collect()
}

#[test]
fn agrees_with_a_straight_scan_on_and_off_the_track() {
    let layout = circuit();
    let grid = SampleGrid::build(&layout.samples).unwrap();
    // Points on the track, beside it, and far outside the grid on every side.
    for (x, y) in points(3_000, 1_200.0) {
        let found = grid.nearest(&layout.samples, x, y).unwrap();
        assert_eq!(found, scan(&layout.samples, x, y), "at ({x}, {y})");
    }
}

#[test]
fn equally_near_samples_give_the_lowest_index() {
    // The closed lap's last sample repeats its first, as a closed layout's does.
    let samples = [at(0.0, 0.0), at(20.0, 0.0), at(40.0, 0.0), at(0.0, 0.0)];
    let grid = SampleGrid::build(&samples).unwrap();
    assert_eq!(grid.nearest(&samples, -3.0, 1.0), Some(0));
    // Half-way between two samples in different cells: the first one wins.
    assert_eq!(grid.nearest(&samples, 10.0, 7.0), Some(0));
    assert_eq!(grid.nearest(&samples, 30.0, -7.0), Some(1));
}

#[test]
fn points_that_are_not_finite_are_left_to_the_scan() {
    let samples = [at(0.0, 0.0), at(20.0, 0.0)];
    let grid = SampleGrid::build(&samples).unwrap();
    assert_eq!(grid.nearest(&samples, f64::NAN, 0.0), None);
    assert_eq!(grid.nearest(&samples, 0.0, f64::INFINITY), None);
}

#[test]
fn no_grid_for_no_samples_or_broken_positions() {
    assert!(SampleGrid::build(&[]).is_none());
    assert!(SampleGrid::build(&[at(0.0, 0.0), at(f64::NAN, 1.0)]).is_none());
    assert!(bounds(&[]).is_none());
    assert_eq!(
        bounds(&[at(1.0, -2.0), at(-3.0, 4.0)]),
        Some(((-3.0, -2.0), (1.0, 4.0)))
    );
}

#[test]
fn a_single_sample_is_one_cell() {
    let samples = [at(5.0, 5.0)];
    let grid = SampleGrid::build(&samples).unwrap();
    assert_eq!(grid.size, (1, 1));
    assert_eq!(grid.cell_m, MIN_CELL_M);
    assert_eq!(grid.nearest(&samples, 900.0, -900.0), Some(0));
}

#[test]
fn a_very_spread_layout_keeps_to_the_cell_limit() {
    // Two samples 1,000 km apart would need billions of 8 m cells.
    let samples = [at(0.0, 0.0), at(1.0e6, 1.0e6), at(1.0e6, 0.0)];
    let grid = SampleGrid::build(&samples).unwrap();
    assert!(grid.size.0 * grid.size.1 <= MAX_CELLS);
    assert!(grid.cell_m > MIN_CELL_M);
    assert_eq!(grid.nearest(&samples, 9.0e5, 1.0e5), Some(2));
}

#[test]
fn cells_keep_their_samples_in_order() {
    let samples = [at(1.0, 1.0), at(30.0, 1.0), at(2.0, 2.0), at(3.0, 1.0)];
    let grid = SampleGrid::build(&samples).unwrap();
    let first = grid.cell_of(1.0, 1.0);
    assert_eq!(
        &grid.items[grid.starts[first]..grid.starts[first + 1]],
        &[0, 2, 3]
    );
    assert_eq!(grid.starts.len(), grid.size.0 * grid.size.1 + 1);
    // Points beyond the grid clamp onto its edge cells.
    assert_eq!(grid.column_row(-50.0, 500.0), (0, grid.size.1 - 1));
}

#[test]
fn rings_visit_each_cell_once() {
    let samples = [at(0.0, 0.0), at(80.0, 80.0)];
    let grid = SampleGrid::build(&samples).unwrap();
    let cells = grid.size.0 * grid.size.1;
    let mut seen = vec![0; cells];
    // From an off-centre cell, rings out to the grid's size cover every cell exactly once.
    for ring in 0..grid.size.0.max(grid.size.1) {
        grid.visit_ring((2, 7), ring, |c| seen[c] += 1);
    }
    assert!(seen.iter().all(|&n| n == 1));
    assert_eq!(grid.block((0, 0), 3), ((0, 3), (0, 3)));
}

#[test]
fn the_search_stops_once_nothing_unseen_can_be_nearer() {
    let samples = [at(0.0, 0.0), at(80.0, 80.0)];
    let grid = SampleGrid::build(&samples).unwrap();
    // From the middle cell, the unseen cells start one cell away on every side.
    let centre = grid.column_row(44.0, 44.0);
    let bound = grid.unseen_bound(centre, 0, 44.0, 44.0).unwrap();
    assert!(bound > 3.9 && bound <= 4.0);
    // A block covering the grid leaves nothing unseen.
    assert_eq!(grid.unseen_bound(centre, 20, 44.0, 44.0), None);
}

#[test]
fn the_cache_builds_once_and_clones_empty() {
    let layout = circuit();
    let cache = NearestCache::default();
    assert_eq!(format!("{cache:?}"), "NearestCache(empty)");
    let first = cache.grid(&layout.samples).unwrap();
    assert!(std::ptr::eq(cache.grid(&layout.samples).unwrap(), first));
    assert_eq!(format!("{cache:?}"), "NearestCache(built)");
    // A clone starts empty but still compares equal.
    let copy = cache.clone();
    assert_eq!(format!("{copy:?}"), "NearestCache(empty)");
    assert_eq!(copy, cache);
    assert!(NearestCache::default().grid(&[]).is_none());
}

#[test]
fn a_layout_position_matches_the_scan_with_or_without_the_grid() {
    let layout = circuit();
    for (x, y) in points(200, 900.0) {
        // A range covering the whole lap is scanned; no range uses the grid.
        let scanned = layout.position_of(x, y, Some((0.0, layout.length_m)));
        assert_eq!(layout.position_of(x, y, None), scanned);
    }
}
