//! Unit tests for the parent module.
use super::*;

/// A vertex at `(x, y)`, height 0.
fn v(x: f64, y: f64) -> GroundVertex {
    GroundVertex {
        x,
        y,
        height_m: 0.0,
    }
}

#[test]
fn a_point_on_a_segment_is_on_it_and_one_beside_or_past_it_is_not() {
    let (a, b) = (v(0.0, 0.0), v(10.0, 0.0));
    assert!(on_segment(v(4.0, 0.0), a, b));
    assert!(on_segment(v(4.0, ON_EDGE_M / 2.0), a, b));
    assert!(!on_segment(v(4.0, 0.01), a, b));
    // Past an end the nearest point is the end.
    assert!(!on_segment(v(10.5, 0.0), a, b));
    // A segment of no length is only its own point.
    assert!(on_segment(a, a, a));
    assert!(!on_segment(b, a, a));
}

#[test]
fn an_edge_is_along_a_chain_when_both_ends_lie_on_one_of_its_edges() {
    let chain = vec![v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0)];
    assert!(along_any_chain(
        v(2.0, 0.0),
        v(8.0, 0.0),
        std::slice::from_ref(&chain)
    ));
    // Ends on two different edges, or off the chain, or on its missing closing edge.
    assert!(!along_any_chain(
        v(2.0, 0.0),
        v(10.0, 5.0),
        std::slice::from_ref(&chain)
    ));
    assert!(!along_any_chain(
        v(2.0, 1.0),
        v(8.0, 1.0),
        std::slice::from_ref(&chain)
    ));
    assert!(!along_any_chain(
        v(5.0, 5.0),
        v(1.0, 1.0),
        std::slice::from_ref(&chain)
    ));
    assert!(!along_any_chain(v(2.0, 0.0), v(8.0, 0.0), &[]));
}
