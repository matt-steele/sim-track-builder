//! The dummies AC reads for the grid, pit boxes, hotlap start and timing gates.
//!
//! Each is a transform node with a unit-cube mesh of the same name beneath it,
//! as in Mugello. The transform's matrix is row-major: side, up and forward
//! axes, then the position, so the node faces down the track.

use crate::grid::GridShape;
pub use crate::grid::MAX_SLOTS;
use crate::kn5::{Mesh, Node, NodeKind, Vertex};
use crate::math::{UP, Vec3};
use crate::mesh::bounding_sphere;
use crate::track::{Centreline, Frame};

/// Gap between the back of the grid and the hotlap start, metres.
const HOTLAP_GAP_M: f64 = 12.0;
/// How far timing gate markers sit outside the road edge, metres.
const GATE_MARGIN_M: f64 = 1.0;
/// Number of timing gates: start/finish plus two sector lines.
pub const TIMING_GATES: usize = 3;

/// How many of each marker to place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkerLayout {
    /// Grid slots, 1 to [`MAX_SLOTS`].
    pub grid_slots: usize,
    /// Pit boxes, 1 to [`MAX_SLOTS`].
    pub pit_boxes: usize,
}

/// How far behind and ahead of the start line the markers reach, in metres, as
/// `(behind, ahead)`, when placed in `shape`. Both are positive. The stretch must be
/// straight road.
///
/// Without a pit lane the pit boxes sit beside the road, ahead of the line; a pit lane
/// (T-039) places them on the lane instead.
#[must_use]
pub fn marker_extent(layout: MarkerLayout, shape: &GridShape) -> (f64, f64) {
    // The hotlap start sits a gap behind the back of the grid; pits run ahead of the line.
    (
        hotlap_setback(layout, shape),
        shape.pits_reach(layout.pit_boxes),
    )
}

/// Distance of the hotlap start behind the start line: past the back of the grid.
fn hotlap_setback(layout: MarkerLayout, shape: &GridShape) -> f64 {
    shape.grid_depth(layout.grid_slots) + HOTLAP_GAP_M
}

/// The 4x4 row-major matrix for a node at `frame` heading along the track. The
/// axes are orthonormal and follow the road: up is the surface normal, forward
/// is the heading kept square to it, so a car placed on a slope or a banking
/// sits flat on the road.
fn matrix(frame: &Frame) -> [f32; 16] {
    // Rows: side (x axis), up (y axis), forward (z axis), then the translation.
    let up = frame.normal();
    let forward = (frame.forward - up * frame.forward.dot(up)).normalized();
    let side = up.cross(forward);
    let [sx, sy, sz] = side.to_f32();
    let [ux, uy, uz] = up.to_f32();
    let [fx, fy, fz] = forward.to_f32();
    let [px, py, pz] = frame.position.to_f32();
    [
        sx, sy, sz, 0.0, ux, uy, uz, 0.0, fx, fy, fz, 0.0, px, py, pz, 1.0,
    ]
}

/// A frame at `distance` along the lap, moved `lateral` metres towards the side.
fn placed(line: &Centreline, distance: f64, lateral: f64) -> Frame {
    // Sample the loop, then shift the centre sideways keeping the heading.
    let mut frame = line.sample_at(distance);
    frame.position = frame.point_at(lateral);
    frame
}

/// A dummy named `name` at `frame`, with a unit-cube mesh of the same name beneath it.
fn marker(name: &str, frame: &Frame, material: i32) -> Node {
    let mut node = Node::dummy(name, matrix(frame));
    node.children.push(Node::mesh(name, marker_mesh(material)));
    node
}

/// A unit cube (24 vertices, 36 indices) centred on the origin, as Mugello uses.
#[must_use]
pub fn marker_mesh(material: i32) -> Mesh {
    // Each face: outward normal and a tangent; the bitangent is normal × tangent.
    let faces = [
        (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)),
        (Vec3::new(-1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0)),
        (UP, Vec3::new(1.0, 0.0, 0.0)),
        (-UP, Vec3::new(-1.0, 0.0, 0.0)),
        (Vec3::new(0.0, 0.0, 1.0), Vec3::new(-1.0, 0.0, 0.0)),
        (Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 0.0)),
    ];
    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    for (normal, tangent) in faces {
        // Four corners, counter-clockwise seen from outside, then two triangles.
        let bitangent = normal.cross(tangent);
        let base = vertices.len() as u16;
        for (u, v) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
            vertices.push(Vertex {
                position: (normal * 0.5 + tangent * u + bitangent * v).to_f32(),
                normal: normal.to_f32(),
                uv: [u as f32 + 0.5, v as f32 + 0.5],
                tangent: tangent.to_f32(),
            });
        }
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let (bounds_center, bounds_radius) = bounding_sphere(&vertices);
    Mesh {
        cast_shadows: true,
        visible: true,
        transparent: false,
        vertices,
        indices,
        material,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center,
        bounds_radius,
        renderable: true,
    }
}

/// Builds every marker node for a track whose start line is at distance 0.
///
/// Inputs: the centreline, how many slots and boxes, their `shape` (T-023), and the
/// material the marker cubes use. Output: nodes to add under the root. Grid slot 0 is
/// the pole, nearest the start line; slots fill each row across going back. Pit boxes
/// run along the pit side of the road past the start line. Timing gate 0 is the
/// start/finish line, with gates 1 and 2 a third and two thirds round the lap.
#[must_use]
pub fn place_markers(
    line: &Centreline,
    layout: MarkerLayout,
    shape: &GridShape,
    material: i32,
) -> Vec<Node> {
    let pits = beside_road_pits(line, layout.pit_boxes, shape);
    place_markers_with_pits(line, layout, shape, &pits, material)
}

/// Where `count` pit boxes go on a track without a pit lane: outside the road edge on
/// `shape`'s pit side, in order along the straight past the start line.
fn beside_road_pits(line: &Centreline, count: usize, shape: &GridShape) -> Vec<Frame> {
    (0..count)
        .map(|index| {
            let distance = shape.pit_ahead(index);
            let frame = line.sample_at(distance);
            let lateral = shape.pit_lateral(frame.half_width_left, frame.half_width_right);
            placed(line, distance, lateral)
        })
        .collect()
}

/// Builds every marker node as [`place_markers`] does, but with the pit boxes at
/// `pits` (a pit lane's boxes, T-039) instead of beside the road. `layout.pit_boxes`
/// is not used: there is one `AC_PIT_n` per frame in `pits`.
#[must_use]
pub fn place_markers_with_pits(
    line: &Centreline,
    layout: MarkerLayout,
    shape: &GridShape,
    pits: &[Frame],
    material: i32,
) -> Vec<Node> {
    let mut nodes = Vec::new();
    // Grid: the slots in `shape`'s rows and columns, pole at the front.
    for slot in 0..layout.grid_slots {
        let (behind, lateral) = shape.slot_offset(slot);
        let frame = placed(line, -behind, lateral);
        nodes.push(marker(&format!("AC_START_{slot}"), &frame, material));
    }
    for (index, frame) in pits.iter().enumerate() {
        nodes.push(marker(&format!("AC_PIT_{index}"), frame, material));
    }
    nodes.push(marker(
        "AC_HOTLAP_START_0",
        &placed(line, -hotlap_setback(layout, shape), 0.0),
        material,
    ));
    // Timing gates sit just outside each road edge, facing along the track.
    for gate in 0..TIMING_GATES {
        let distance = line.length() * gate as f64 / TIMING_GATES as f64;
        let frame = line.sample_at(distance);
        for (suffix, lateral) in [
            ("L", frame.half_width_left + GATE_MARGIN_M),
            ("R", -(frame.half_width_right + GATE_MARGIN_M)),
        ] {
            let at = placed(line, distance, lateral);
            nodes.push(marker(&format!("AC_TIME_{gate}_{suffix}"), &at, material));
        }
    }
    nodes
}

/// Whether a node is a marker dummy (a transform whose name starts with `AC_`).
#[must_use]
pub fn is_marker(node: &Node) -> bool {
    node.name.starts_with("AC_") && matches!(node.kind, NodeKind::Dummy { .. })
}

#[cfg(test)]
mod tests;
