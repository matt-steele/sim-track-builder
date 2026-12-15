//! Unit tests for marker placement.

use super::*;
use crate::grid::GridShape;
use crate::kn5::NodeKind;
use crate::track::{CentrelineSource, OvalSpec};

/// The default oval's centreline.
fn line() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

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

/// The marker named `name` among `nodes`.
fn find<'a>(nodes: &'a [Node], name: &str) -> &'a Node {
    nodes
        .iter()
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Forward axis (matrix row 2) of a marker.
fn forward(node: &Node) -> Vec3 {
    let NodeKind::Dummy { matrix } = node.kind else {
        panic!("not a dummy")
    };
    Vec3::new(
        f64::from(matrix[8]),
        f64::from(matrix[9]),
        f64::from(matrix[10]),
    )
}

#[test]
fn places_every_required_marker() {
    // Grid, pits and hotlap start; the timing gates come from `scene::timing`.
    let nodes = place_markers(
        &line(),
        MarkerLayout {
            grid_slots: 4,
            pit_boxes: 2,
        },
        &GridShape::default(),
        1,
    );
    let names: Vec<_> = nodes.iter().map(|n| n.name.as_str()).collect();
    for want in [
        "AC_START_0",
        "AC_START_3",
        "AC_PIT_0",
        "AC_PIT_1",
        "AC_HOTLAP_START_0",
    ] {
        assert!(names.contains(&want), "missing {want}");
    }
    assert_eq!(nodes.len(), 4 + 2 + 1);
    assert!(names.iter().all(|n| !n.starts_with("AC_TIME")));
    assert!(nodes.iter().all(is_marker));
}

#[test]
fn each_dummy_holds_a_mesh_of_the_same_name() {
    // As in Mugello, `AC_START_0` has a child mesh `AC_START_0`.
    for node in place_markers(
        &line(),
        MarkerLayout {
            grid_slots: 1,
            pit_boxes: 1,
        },
        &GridShape::default(),
        7,
    ) {
        assert_eq!(node.children.len(), 1);
        assert_eq!(node.children[0].name, node.name);
        let NodeKind::Mesh(mesh) = &node.children[0].kind else {
            panic!("not a mesh")
        };
        assert_eq!(mesh.material, 7);
    }
}

#[test]
fn markers_face_the_direction_of_travel() {
    // The oval's start line is mid-straight heading +X; every marker's forward axis is +X there.
    let nodes = place_markers(
        &line(),
        MarkerLayout {
            grid_slots: 2,
            pit_boxes: 1,
        },
        &GridShape::default(),
        0,
    );
    for name in ["AC_START_0", "AC_START_1", "AC_PIT_0", "AC_HOTLAP_START_0"] {
        assert!(
            (forward(find(&nodes, name)) - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-5,
            "{name}"
        );
    }
}

#[test]
fn grid_runs_back_from_the_line_in_two_staggered_columns() {
    // The line is at x = 250. Slot 0 is the pole: 8 m behind it. Slot 1 is staggered 4 m
    // further back on the other column; slot 2 is 8 m behind the pole, same column.
    let nodes = place_markers(
        &line(),
        MarkerLayout {
            grid_slots: 3,
            pit_boxes: 1,
        },
        &GridShape::default(),
        0,
    );
    let (s0, s1, s2) = (
        position(find(&nodes, "AC_START_0")),
        position(find(&nodes, "AC_START_1")),
        position(find(&nodes, "AC_START_2")),
    );
    assert!((s0.x - 242.0).abs() < 1e-5 && (s2.x - 234.0).abs() < 1e-5);
    assert!((s1.x - 238.0).abs() < 1e-5 && (s0.z - s2.z).abs() < 1e-5);
    // Heading +X, side is -Z: slot 0 sits 3 m to the side, slot 1 on the other column.
    assert!((s0.z + 3.0).abs() < 1e-5 && (s1.z - 3.0).abs() < 1e-5);
}

#[test]
fn pits_sit_right_of_the_road() {
    // Right of the road is +Z here (away from the side vector), 10 m beyond the 7 m edge.
    let nodes = place_markers(
        &line(),
        MarkerLayout {
            grid_slots: 1,
            pit_boxes: 2,
        },
        &GridShape::default(),
        0,
    );
    assert!((position(find(&nodes, "AC_PIT_0")).z - 17.0).abs() < 1e-5);
    assert!((position(find(&nodes, "AC_PIT_1")).x - 278.0).abs() < 1e-5);
}

#[test]
fn marker_cube_is_a_unit_outward_cube() {
    // 24 vertices, 36 indices, radius sqrt(3)/2, and every triangle faces along its normal.
    let mesh = marker_mesh(5);
    assert_eq!(
        (mesh.vertices.len(), mesh.indices.len(), mesh.material),
        (24, 36, 5)
    );
    assert!((f64::from(mesh.bounds_radius) - 0.75_f64.sqrt()).abs() < 1e-4);
    for tri in mesh.indices.chunks(3) {
        let p = |i: u16| {
            let [x, y, z] = mesh.vertices[usize::from(i)].position;
            Vec3::new(f64::from(x), f64::from(y), f64::from(z))
        };
        let [nx, ny, nz] = mesh.vertices[usize::from(tri[0])].normal;
        let normal = Vec3::new(f64::from(nx), f64::from(ny), f64::from(nz));
        let face = (p(tri[1]) - p(tri[0])).cross(p(tri[2]) - p(tri[0]));
        assert!(face.dot(normal) > 0.0);
    }
}

#[test]
fn is_marker_needs_an_ac_name_and_a_dummy() {
    // A mesh named AC_x, or a dummy with another name, is not a marker.
    assert!(is_marker(&Node::dummy("AC_PIT_3", crate::kn5::IDENTITY)));
    assert!(!is_marker(&Node::dummy("road", crate::kn5::IDENTITY)));
    assert!(!is_marker(&Node::mesh("AC_X", marker_mesh(0))));
}

#[test]
fn extent_covers_the_grid_and_pits() {
    // 12 staggered slots 4 m apart: the grid is 8 + 11 * 4 = 52 m deep and the hotlap start 12 m behind it. 12 pits: 20 + 11 * 8 = 108 m ahead.
    assert_eq!(
        marker_extent(
            MarkerLayout {
                grid_slots: 12,
                pit_boxes: 12
            },
            &GridShape::default()
        ),
        (64.0, 108.0)
    );
    // A single slot still reaches back to the pole and the hotlap start.
    assert_eq!(
        marker_extent(
            MarkerLayout {
                grid_slots: 1,
                pit_boxes: 1
            },
            &GridShape::default()
        ),
        (20.0, 20.0)
    );
}

#[test]
fn given_pit_frames_replace_the_boxes_beside_the_road() {
    let line = line();
    let layout = MarkerLayout {
        grid_slots: 2,
        pit_boxes: 12,
    };
    let pits = [line.sample_at(50.0), line.sample_at(60.0)];
    let nodes = place_markers_with_pits(&line, layout, &GridShape::default(), &pits, 0);
    let boxes: Vec<&Node> = nodes
        .iter()
        .filter(|n| n.name.starts_with("AC_PIT_"))
        .collect();
    assert_eq!(boxes.len(), 2);
    assert!((position(find(&nodes, "AC_PIT_1")) - pits[1].position).length() < 1e-4);
    // Without given frames, the layout's count of boxes goes beside the road.
    assert_eq!(beside_road_pits(&line, 3, &GridShape::default()).len(), 3);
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
fn moved_slots_and_boxes_widen_the_extent_and_export_where_they_were_moved() {
    use crate::grid::Nudge;
    let mut shape = GridShape::default();
    let layout = MarkerLayout {
        grid_slots: 12,
        pit_boxes: 12,
    };
    let (behind, ahead) = marker_extent(layout, &shape);
    // Pole moved 20 m ahead of the line reaches 12 m past it (8 m setback), less than the pits.
    shape.slot_nudges[0] = Nudge {
        along_m: 20.0,
        lateral_m: 0.0,
    };
    assert_eq!(marker_extent(layout, &shape), (behind, ahead));
    // A box moved 60 m back is 40 m behind the line (first box 20 m ahead).
    shape.box_nudges[0] = Nudge {
        along_m: -40.0,
        lateral_m: 0.0,
    };
    assert_eq!(marker_extent(layout, &shape).0, behind.max(20.0));
    shape.slot_nudges[0] = Nudge::NONE;
    shape.slot_nudges[1] = Nudge {
        along_m: 0.0,
        lateral_m: 4.0,
    };
    let line = line();
    let moved = place_markers(&line, layout, &shape, 0);
    let plain = place_markers(&line, layout, &GridShape::default(), 0);
    // Slot 1 moved 4 m left; slot 2 stayed.
    let (a, b) = (
        position(find(&moved, "AC_START_1")),
        position(find(&plain, "AC_START_1")),
    );
    assert!(((a - b).length() - 4.0).abs() < 1e-3);
    assert_eq!(
        position(find(&moved, "AC_START_2")),
        position(find(&plain, "AC_START_2"))
    );
}
