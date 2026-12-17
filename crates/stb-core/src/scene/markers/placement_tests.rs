//! Unit tests for marker extents and placing markers round a start line that is not
//! at the road's start (a point-to-point road's start gate, T-071).

use super::*;
use crate::grid::GridShape;
use crate::kn5::NodeKind;
use crate::track::{CentrelineSource, OvalSpec};

/// Position stored in a marker's matrix.
fn position(node: &Node) -> Vec3 {
    let NodeKind::Dummy { matrix } = node.kind else {
        panic!("not a dummy")
    };
    Vec3::new(
        f64::from(matrix[12]),
        f64::from(matrix[13]),
        f64::from(matrix[14]),
    )
}

#[test]
fn pits_beside_the_grid_need_no_room_ahead() {
    // T-074: six boxes from 40 m behind the line (-40 to 0) share the grid's stretch: 40 m back is under the 64 m the dozen slots and hotlap start need, and nothing is needed ahead.
    let shape = GridShape {
        pit_first_m: -40.0,
        ..GridShape::default()
    };
    let layout = MarkerLayout {
        grid_slots: 12,
        pit_boxes: 6,
    };
    assert_eq!(marker_extent(layout, &shape), (64.0, 0.0));
    // Boxes starting further back than the grid reaches set the room behind.
    let far = GridShape {
        pit_first_m: -100.0,
        ..GridShape::default()
    };
    assert_eq!(marker_extent(layout, &far), (100.0, 0.0));
}

#[test]
fn markers_follow_the_start_line_along_the_road() {
    // Markers round a line about 30 m on stand where the restarted loop puts them.
    let line = OvalSpec::default().centreline().unwrap();
    let layout = MarkerLayout {
        grid_slots: 3,
        pit_boxes: 2,
    };
    let shape = GridShape::default();
    // The restarted loop begins on the sample at or after 30 m.
    let at = crate::scene::start_sample_distance(&line, 30.0);
    let moved = place_markers(&line, at, layout, &shape, 0);
    let rotated = crate::scene::starting_at(&line, at).unwrap();
    let there = place_markers(&rotated, 0.0, layout, &shape, 0);
    assert_eq!(moved.len(), there.len());
    for (a, b) in moved.iter().zip(&there) {
        assert_eq!(a.name, b.name);
        assert!((position(a) - position(b)).length() < 0.05, "{}", a.name);
    }
}

#[test]
fn grid_pits_stand_on_the_grid_slots_behind_the_gate() {
    // T-193: the boxes of a point-to-point road take the slots' places, and wrap past them.
    let line = OvalSpec::default().centreline().unwrap();
    let layout = MarkerLayout {
        grid_slots: 3,
        pit_boxes: 5,
    };
    let shape = GridShape::default();
    let slots = place_markers(&line, 60.0, layout, &shape, 0);
    let pits = grid_pits(&line, 60.0, layout, &shape);
    assert_eq!(pits.len(), 5);
    for (index, frame) in pits.iter().enumerate() {
        let slot = slots
            .iter()
            .find(|n| n.name == format!("AC_START_{}", index % 3))
            .unwrap();
        assert!((position(slot) - frame.position).length() < 0.05, "{index}");
    }
    // With no slots there is still a place for each box.
    let none = MarkerLayout {
        grid_slots: 0,
        pit_boxes: 2,
    };
    assert_eq!(grid_pits(&line, 60.0, none, &shape).len(), 2);
}
