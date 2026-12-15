//! Unit tests for the top-down preview.

use super::*;
use crate::editor::kinds::ElementKind;
use stb_core::layout::{ElementSpec, StraightSpec, TrackSpec, build_layout};

/// A straight 100 m east, 10 m wide.
fn straight() -> Layout {
    build_layout(&TrackSpec {
        elements: vec![ElementSpec::Straight(StraightSpec {
            width_m: 10.0,
            length_m: Some(100.0),
        })],
        ..TrackSpec::default()
    })
    .unwrap()
}

#[test]
fn edges_sit_either_side_with_north_up() {
    let p = preview(&straight());
    assert_eq!(p.left.len(), p.centre.len());
    assert_eq!(p.right.len(), p.elements.len());
    // Heading east, left is north, which is -z.
    assert_eq!(p.left[0], [0.0, -5.0]);
    assert_eq!(p.right[0], [0.0, 5.0]);
    assert!(p.elements.iter().all(|&e| e == 0));
}

#[test]
fn clicks_pick_the_nearest_element() {
    let layout = build_layout(&TrackSpec {
        elements: vec![
            ElementKind::Straight.create(10.0),
            ElementKind::Corner.create(10.0),
        ],
        ..TrackSpec::default()
    })
    .unwrap();
    assert_eq!(pick(&layout, 1.0, 0.0), Some(0));
    let end = layout.samples.last().unwrap().pose;
    assert_eq!(pick(&layout, end.x, -end.y), Some(1));
    assert_eq!(pick(&layout, 0.0, 500.0), None);
}

#[test]
fn open_ends_far_apart_cannot_close() {
    let state = loop_state(&straight());
    assert!(!state.closed && !state.can_close);
    assert!((state.gap_m - 100.0).abs() < 1e-9);
}

#[test]
fn a_square_can_close_and_then_is_closed() {
    let mut elements = Vec::new();
    for _ in 0..4 {
        elements.push(ElementKind::Straight.create(8.0));
        let mut corner = ElementKind::Corner.create(8.0);
        crate::editor::fields::set(&mut corner, crate::editor::fields::Field::TurnDeg, 90.0)
            .unwrap();
        elements.push(corner);
    }
    let mut spec = TrackSpec {
        elements,
        ..TrackSpec::default()
    };
    let open = loop_state(&build_layout(&spec).unwrap());
    assert!(open.can_close && !open.closed);
    spec.closed = true;
    let closed = loop_state(&build_layout(&spec).unwrap());
    assert!(closed.closed && !closed.can_close);
}
