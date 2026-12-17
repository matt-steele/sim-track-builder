//! Unit tests for the beam descriptions.

use super::*;

#[test]
fn only_the_slab_is_drawn_without_collision() {
    assert!(!Part::Slab.collides());
    assert!(Part::Parapet.collides());
    assert!(Part::Abutment.collides());
    assert!(Part::Pier.collides());
}
