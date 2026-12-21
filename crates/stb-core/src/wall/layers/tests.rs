//! Unit tests for the parent module.
use super::*;
use crate::math::Vec3;

/// Two sections of a barrier `total_m` thick, standing along +x with the road at z = 0.
fn sections(total_m: f64) -> Vec<WallSection> {
    [0.0, 1.0]
        .into_iter()
        .map(|x| WallSection {
            near: Vec3::new(x, 0.0, 0.0),
            far: Vec3::new(x, 0.0, total_m),
            along_m: x,
        })
        .collect()
}

#[test]
fn a_wall_without_layers_is_one_part() {
    let s = sections(0.3);
    let parts = split_wall(WallKind::Armco, 0, true, &s);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].look, WallLook::Armco);
    assert_eq!(parts[0].sections, s);
}

#[test]
fn other_kinds_ignore_layers() {
    let s = sections(0.6);
    let parts = split_wall(WallKind::Concrete, 2, false, &s);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].look, WallLook::Concrete);
}

#[test]
fn layers_stack_in_front_of_the_rails_without_overlap() {
    let total = 0.3 + 2.0 * LAYER_DEPTH_M;
    let parts = split_wall(WallKind::Armco, 2, false, &sections(total));
    // Rails, then crash and standoffs for each of two layers.
    let looks: Vec<_> = parts.iter().map(|p| p.look).collect();
    assert_eq!(
        looks,
        [
            WallLook::Armco,
            WallLook::Crash,
            WallLook::Standoff,
            WallLook::Crash,
            WallLook::Standoff
        ]
    );
    // The rails sit at the back and the outermost crash block on the road face.
    assert!((parts[0].sections[0].far.z - total).abs() < 1e-9);
    assert!((parts[0].sections[0].near.z - (total - 0.3)).abs() < 1e-9);
    assert!(parts[1].sections[0].near.z.abs() < 1e-9);
    // Each part starts where the one in front of it ends, so the whole is filled.
    let mut edges: Vec<(f64, f64)> = parts
        .iter()
        .map(|p| (p.sections[0].near.z, p.sections[0].far.z))
        .collect();
    edges.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(edges.windows(2).all(|w| (w[0].1 - w[1].0).abs() < 1e-9));
    assert!((edges[edges.len() - 1].1 - total).abs() < 1e-9);
    // Texture distance along the wall is kept.
    assert_eq!(parts[1].sections[1].along_m, 1.0);
}

#[test]
fn the_advertising_surface_is_on_the_outermost_crash_block_only() {
    let parts = split_wall(
        WallKind::Armco,
        3,
        true,
        &sections(0.3 + 3.0 * LAYER_DEPTH_M),
    );
    let ads = parts.iter().filter(|p| p.look == WallLook::CrashAd).count();
    assert_eq!(ads, 1);
    assert_eq!(parts[1].look, WallLook::CrashAd);
    assert_eq!(parts.len(), 7);
}

#[test]
fn more_layers_than_allowed_are_capped() {
    let parts = split_wall(WallKind::Armco, 9, false, &sections(3.0));
    assert_eq!(parts.len(), 1 + 2 * usize::from(MAX_LAYERS));
}
