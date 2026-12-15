//! Unit tests for timing gate placement.

use super::*;
use crate::kn5::NodeKind;
use crate::math::Vec3;
use crate::track::{CentrelineSource, OvalSpec};

/// The default oval's centreline: start line mid-straight at x = 250, heading +X,
/// 14 m wide.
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

#[test]
fn start_line_alone_is_one_gate_pair() {
    let nodes = timing_gates(&line(), 0.0, &[], 3);
    let names: Vec<_> = nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["AC_TIME_0_L", "AC_TIME_0_R"]);
}

#[test]
fn sector_lines_number_on_from_the_start_line() {
    let nodes = timing_gates(&line(), 0.0, &[100.0, 400.0], 3);
    let names: Vec<_> = nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "AC_TIME_0_L",
            "AC_TIME_0_R",
            "AC_TIME_1_L",
            "AC_TIME_1_R",
            "AC_TIME_2_L",
            "AC_TIME_2_R"
        ]
    );
    // Each is a dummy holding a cube of the same name in the given material.
    for node in &nodes {
        assert!(crate::scene::is_marker(node));
        let NodeKind::Mesh(mesh) = &node.children[0].kind else {
            panic!("not a mesh")
        };
        assert_eq!(
            (node.children[0].name.as_str(), mesh.material),
            (node.name.as_str(), 3)
        );
    }
}

#[test]
fn gates_straddle_the_road_a_margin_outside_its_edges() {
    // Heading +X the side vector is -Z: left is -Z, right +Z, 7 m edge plus the margin.
    let nodes = timing_gates(&line(), 0.0, &[], 0);
    let edge = 7.0 + GATE_MARGIN_M;
    assert!((position(find(&nodes, "AC_TIME_0_L")).z + edge).abs() < 1e-5);
    assert!((position(find(&nodes, "AC_TIME_0_R")).z - edge).abs() < 1e-5);
    assert!((position(find(&nodes, "AC_TIME_0_L")).x - 250.0).abs() < 1e-5);
}

#[test]
fn a_sector_gate_sits_at_its_distance_along_the_lap() {
    // 30 m past the start line is still on the straight: x = 280.
    let nodes = timing_gates(&line(), 0.0, &[30.0], 0);
    let left = position(find(&nodes, "AC_TIME_1_L"));
    let right = position(find(&nodes, "AC_TIME_1_R"));
    assert!((left.x - 280.0).abs() < 1e-5 && (right.x - 280.0).abs() < 1e-5);
}

#[test]
fn a_separate_timing_line_moves_every_gate_past_the_start_line() {
    // Timing line 30 m past the start line, a sector 20 m after it: x = 280 and 300.
    let nodes = timing_gates(&line(), 30.0, &[20.0], 0);
    assert!((position(find(&nodes, "AC_TIME_0_L")).x - 280.0).abs() < 1e-5);
    assert!((position(find(&nodes, "AC_TIME_1_L")).x - 300.0).abs() < 1e-5);
}

#[test]
fn gates_past_the_end_of_the_lap_wrap_to_its_start() {
    // A timing line 10 m before the start line wraps onto the lap's end.
    let lap = line().length();
    let nodes = timing_gates(&line(), lap - 10.0, &[], 0);
    assert!((position(find(&nodes, "AC_TIME_0_L")).x - 240.0).abs() < 1e-5);
}
