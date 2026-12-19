//! Unit tests for how a kerb beside an area bends its boundary.
use super::tests::trap;
use super::*;
use crate::ground::past_kerbs::KERB_FADE_M;
use crate::kerb::KerbBands;
use crate::layout::Layout;
use crate::pit::test_support::{ROAD_WIDTH_M, ids, stadium};
use crate::surface::FlatSurface;

/// Largest change in turning angle between neighbouring boundary samples that lie
/// at least `clear_m` from the road, radians.
fn sharpest_bend(outer: &[GroundVertex], layout: &Layout, clear_m: f64) -> f64 {
    // Step 1: the turn at each interior sample.
    let turns: Vec<f64> = outer
        .windows(3)
        .map(|w| {
            let a = (w[1].y - w[0].y).atan2(w[1].x - w[0].x);
            let b = (w[2].y - w[1].y).atan2(w[2].x - w[1].x);
            (b - a + 3.0 * std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI)
                - std::f64::consts::PI
        })
        .collect();
    // Step 2: the largest step from one turn to the next, away from the road.
    let far =
        |v: &GroundVertex| -layout.position_of(v.x, v.y, None).1 - ROAD_WIDTH_M / 2.0 > clear_m;
    turns
        .windows(2)
        .zip(outer.windows(4))
        .filter(|(_, w)| w.iter().all(far))
        .map(|(t, _)| (t[1] - t[0]).abs())
        .fold(0.0, f64::max)
}

#[test]
fn a_kerb_starting_beside_the_area_does_not_bend_its_boundary() {
    let layout = stadium();
    let area = trap();
    // A kerb on the trap's side that starts and tapers in the middle of the area.
    let start = resolve_s(&area.points[0].at, &ids(), &layout).unwrap();
    let kerbs = KerbBands {
        spans: vec![crate::kerb::KerbSpan {
            side: area.side,
            start_s: start,
            length_m: 60.0,
            width_m: 1.5,
            height_m: 0.05,
            shape: crate::kerb::KerbProfile::Flat.shape(),
        }],
        lap_m: layout.length_m,
        closed: layout.closed,
    };
    let bare = outline(&area, &ids(), &layout, &FlatSurface, &KerbBands::default()).unwrap();
    let kerbed = outline(&area, &ids(), &layout, &FlatSurface, &kerbs).unwrap();
    // Away from the road the curve stays as smooth
    // as the bare one (shifting every sample by the kerb beside it put steps in it).
    let (a, b) = (&bare.outer, &kerbed.outer);
    let (bare_bend, kerb_bend) = (
        sharpest_bend(a, &layout, KERB_FADE_M),
        sharpest_bend(b, &layout, KERB_FADE_M),
    );
    assert!(
        kerb_bend < 2.0 * bare_bend + 0.01,
        "{bare_bend} {kerb_bend}"
    );
}
