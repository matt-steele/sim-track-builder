//! Unit tests for the cutouts of the parent module (T-212).
use super::*;
use crate::ground::SurfaceKind;

#[test]
fn a_cutout_is_a_ring_on_the_top_layer_that_never_moves() {
    // A square ring, as a road's edge would make.
    let ring: Vec<GroundVertex> = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]
        .into_iter()
        .map(|(x, y)| GroundVertex {
            x,
            y,
            height_m: 2.0,
        })
        .collect();
    let cutout = AreaOutline::cutout("road", ring.clone());
    assert!(cutout.is_cutout());
    assert_eq!(cutout.layer, CUTOUT_LAYER);
    // The ring is the outline's whole polygon and none of it may move.
    assert_eq!(cutout.ring(), ring);
    assert!(cutout.outer_interior().is_empty());
    // An area is not a cutout, and its inner vertices may move.
    let area = crate::ground::test_support::rectangle(
        "a",
        (0.0, 0.0, 4.0, 4.0),
        0,
        SurfaceKind::Gravel,
        &|_, _| 0.0,
    );
    assert!(!area.is_cutout());
    assert!(!area.outer_interior().is_empty());
}
