//! Unit tests for the preview geometry.

use super::*;
use crate::session::tests::stadium;

#[test]
fn edges_come_from_indexes() {
    assert_eq!(Edge::from_index(EDGE_CENTRE), Ok(Edge::Centre));
    assert_eq!(Edge::from_index(EDGE_LEFT), Ok(Edge::Left));
    assert_eq!(Edge::from_index(EDGE_RIGHT), Ok(Edge::Right));
    assert!(Edge::from_index(7).is_err());
}

#[test]
fn edges_are_a_road_width_apart_with_north_up() {
    let s = Session::default();
    let (left, right, centre) = (
        s.edge(Edge::Left),
        s.edge(Edge::Right),
        s.edge(Edge::Centre),
    );
    assert_eq!(left.len(), centre.len());
    // The layout starts heading east, so the left edge is north: smaller map y.
    assert!((right[0][1] - left[0][1] - 8.0).abs() < 1e-4);
    assert!(left[0][1] < centre[0][1]);
}

#[test]
fn element_edges_cover_one_element_and_meet_the_next() {
    let s = Session::default();
    let all = s.edge(Edge::Centre);
    let first = s.element_edge(0, Edge::Centre);
    let second = s.element_edge(1, Edge::Centre);
    assert!(first.len() > 2 && second.len() > 2);
    assert_eq!(first[first.len() - 1], second[0]);
    assert!(first.len() + second.len() < all.len() + 2);
    assert!(s.element_edge(9, Edge::Centre).is_empty());
}

#[test]
fn picking_finds_the_element_under_the_point() {
    let s = Session::default();
    // The first straight runs east from the origin.
    assert_eq!(s.pick(10.0, 0.0), Some(0));
    assert_eq!(s.pick(10.0, -5.0), Some(0));
    assert_eq!(s.pick(10.0, -50.0), None);
}

#[test]
fn open_ends_point_away_and_vanish_when_closed() {
    let s = Session::default();
    let (start, _finish) = s.open_ends().expect("open");
    assert_eq!(start.at, [0.0, 0.0]);
    assert!((start.outward[0] + 1.0).abs() < 1e-6);
    assert!(stadium().open_ends().is_none());
}

#[test]
fn seams_sit_between_elements() {
    let s = Session::default();
    let seams = s.seams();
    assert_eq!(seams.len(), 2);
    // The first straight is 48 m (six widths), so the first seam is 48 m east.
    assert!((seams[0][0] - 48.0).abs() < 0.3 && seams[0][1].abs() < 1e-3);
}
