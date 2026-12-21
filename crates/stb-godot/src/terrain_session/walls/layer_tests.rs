//! Unit tests for layered metal barriers in the 3D preview.
use super::tests::{session_with, wall};
use super::*;
use stb_core::wall::WallKind;

#[test]
fn a_layered_barrier_draws_each_part_with_its_own_look() {
    let mut s = session_with(Vec::new());
    let mut layered = wall(WallKind::Armco, 0.0);
    (layered.layers, layered.ad) = (1, true);
    s.set_walls(vec![layered]);
    let looks: Vec<WallLook> = s.wall_arrays().iter().map(|a| a.kind).collect();
    // Rails, then the one layer's advertising crash block and its standoffs.
    assert_eq!(
        looks,
        [WallLook::Armco, WallLook::CrashAd, WallLook::Standoff]
    );
}
