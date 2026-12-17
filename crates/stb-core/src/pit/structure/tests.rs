//! Unit tests for the beam descriptions.

use super::*;

#[test]
fn only_the_slab_is_drawn_without_collision() {
    assert!(!Part::Slab.collides());
    assert!(Part::Parapet.collides());
    assert!(Part::Abutment.collides());
    assert!(Part::Pier.collides());
}

#[test]
fn a_tunnels_walls_collide_but_its_roof_is_only_drawn() {
    assert!(Part::TunnelWall.collides());
    assert!(!Part::Roof.collides());
}
