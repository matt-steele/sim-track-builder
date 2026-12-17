//! Unit tests for the parent module.
use super::*;
use crate::terrain_session::TerrainSession;
use crate::terrain_session::tests::frames;
use stb_core::kerb::{KerbShape, KerbSpan, ProfilePoint};

/// Bands with one kerb of `width_m` on `side`, from 50 m for 60 m, on a 200 m open lap.
fn bands(side: Side, width_m: f64) -> KerbBands {
    let flat = [
        ProfilePoint { t: 0.0, rise: 0.0 },
        ProfilePoint { t: 1.0, rise: 0.0 },
    ];
    KerbBands {
        spans: vec![KerbSpan {
            side,
            start_s: 50.0,
            length_m: 60.0,
            width_m,
            height_m: 0.05,
            shape: KerbShape::new(&flat),
        }],
        lap_m: 200.0,
        closed: false,
    }
}

#[test]
fn no_kerbs_make_no_chains() {
    assert!(kerb_chains(&frames(0.0), &KerbBands::default()).is_empty());
}

#[test]
fn a_kerb_is_one_chain_along_its_outer_edge_with_a_bare_frame_either_side() {
    // Frames every 10 m: the kerb is wide from 60 to 100 and bare at 50 and 110, so the chain runs 50..110.
    let chains = kerb_chains(&frames(0.0), &bands(Side::Left, 3.0));
    assert_eq!(chains.len(), 1);
    let chain = &chains[0];
    assert_eq!(chain.len(), 7);
    // Full width mid-kerb: 5 m half width + 3 m kerb; the bare ends sit on the road edge.
    assert!((chain[3].position.z.abs() - 8.0).abs() < 1e-9);
    assert!((chain[0].position.z.abs() - 5.0).abs() < 1e-9);
    assert!(chain.iter().all(|s| s.half_width_m.abs() < 1e-12));
}

#[test]
fn the_two_sides_lie_on_opposite_edges() {
    let left = kerb_chains(&frames(0.0), &bands(Side::Left, 3.0));
    let right = kerb_chains(&frames(0.0), &bands(Side::Right, 3.0));
    assert!(left[0][3].position.z * right[0][3].position.z < 0.0);
}

#[test]
fn a_run_of_one_frame_is_dropped() {
    // A kerb too short to reach a frame leaves nothing for a segment.
    let mut short = bands(Side::Left, 3.0);
    short.spans[0].start_s = 52.0;
    short.spans[0].length_m = 4.0;
    assert!(kerb_chains(&frames(0.0), &short).is_empty());
}

#[test]
fn the_ground_holds_nearer_its_height_past_the_kerbs_outer_edge_in_the_fit() {
    // A road 3 m above the natural ground with a 4 m kerb on its left (-Z): the road edge
    // is at 5 m and the kerb's outer edge at 9 m. Ground 1 m past the kerb's edge is held
    // up by the kerb's chain, where the road's own shoulder would have let it fall
    // (the grid is 4 m, so the height is read between nodes).
    let mut road = frames(0.0);
    for f in &mut road {
        f.position.y = 3.0;
    }
    let mut s = TerrainSession::default();
    s.set_road(&road, false).unwrap();
    let bare = s.ground_height(80.0, -10.0).unwrap();
    s.set_other_roads(kerb_chains(&road, &bands(Side::Left, 4.0)));
    s.set_road(&road, false).unwrap();
    let with_kerb = s.ground_height(80.0, -10.0).unwrap();
    assert!(with_kerb > bare + 0.1, "bare {bare}, with kerb {with_kerb}");
    // Beside a bare road edge the ground is as it was.
    assert!((s.ground_height(80.0, 10.0).unwrap() - bare).abs() < 0.05);
}
