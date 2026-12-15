//! Unit tests for the parent module.
use stb_core::kn5::{Kn5, Node, Vertex};

use super::*;
use crate::testing::{Fixture, mentions, mesh};

/// Side of the test squares, metres.
const SIDE: f32 = 20.0;

/// A collision mesh named `name` with these corners and triangles.
fn ground(name: &str, corners: &[[f32; 3]], indices: Vec<u16>) -> Node {
    let mut m = mesh(corners.len());
    for (v, position) in m.vertices.iter_mut().zip(corners) {
        *v = Vertex {
            position: *position,
            ..Vertex::default()
        };
    }
    m.indices = indices;
    Node::mesh(name, m)
}

/// A flat square from `x0` to `x0 + SIDE` (and z 0 to SIDE) at `height`.
fn square(name: &str, x0: f32, height: f32) -> Node {
    let corners = [
        [x0, height, 0.0],
        [x0 + SIDE, height, 0.0],
        [x0 + SIDE, height, SIDE],
        [x0, height, SIDE],
    ];
    ground(name, &corners, vec![0, 1, 2, 0, 2, 3])
}

/// The collision surface of a model holding `nodes`.
fn surface(nodes: Vec<Node>) -> RoadSurface {
    let mut kn5 = Kn5::default();
    kn5.root.children = nodes;
    RoadSurface::ground_from_kn5s([&kn5])
}

#[test]
fn ground_that_meets_has_no_gaps() {
    // Road and grass side by side at one height share an edge; the outer border has nothing past it.
    let ground = surface(vec![square("1ROAD", 0.0, 2.0), square("1GRASS", SIDE, 2.0)]);
    assert_eq!(open_edges(ground.triangles()).len(), 6);
    assert!(find_gaps(&ground).is_empty());
}

#[test]
fn a_step_between_meshes_is_a_gap() {
    // Grass 30 cm above the road beside it: both facing edges report the step.
    let ground = surface(vec![square("1ROAD", 0.0, 0.0), square("1GRASS", SIDE, 0.3)]);
    let gaps = find_gaps(&ground);
    assert_eq!(gaps.len(), 2, "{gaps:?}");
    assert!(gaps.iter().all(|g| (g.step_m - 0.3).abs() < 1e-6));
    assert!(gaps.iter().all(|g| (g.at.x - f64::from(SIDE)).abs() < 1e-6));
}

#[test]
fn ground_far_above_or_below_is_another_level() {
    // A bridge 3 m over the road's edge is not a gap, and a hair's step is not either.
    let bridge = surface(vec![square("1ROAD", 0.0, 0.0), square("2ROAD", SIDE, 3.0)]);
    assert!(find_gaps(&bridge).is_empty());
    let hair = surface(vec![
        square("1ROAD", 0.0, 0.0),
        square("1GRASS", SIDE, 0.01),
    ]);
    assert!(find_gaps(&hair).is_empty());
}

#[test]
fn a_t_junction_at_the_same_height_meets() {
    // Grass whose edge against the road has a middle corner the road lacks.
    let corners = [
        [SIDE, 0.0, 0.0],
        [2.0 * SIDE, 0.0, 0.0],
        [2.0 * SIDE, 0.0, SIDE],
        [SIDE, 0.0, SIDE],
        [SIDE, 0.0, SIDE / 2.0],
    ];
    let grass = ground("1GRASS", &corners, vec![0, 1, 4, 4, 1, 2, 4, 2, 3]);
    let ground = surface(vec![square("1ROAD", 0.0, 0.0), grass]);
    assert_eq!(open_edges(ground.triangles()).len(), 9);
    assert!(find_gaps(&ground).is_empty());
}

#[test]
fn walls_and_slivers_are_not_ground() {
    // A vertical triangle and a zero-area one are skipped; a slope still counts.
    let flat = Vec3::new(0.0, 0.0, 0.0);
    let wall = [flat, Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
    let sliver = [flat, Vec3::new(1.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0)];
    let slope = [flat, Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 1.0)];
    assert!(!is_floor(&wall) && !is_floor(&sliver) && is_floor(&slope));
    assert!(open_edges(&[wall, sliver]).is_empty());
}

#[test]
fn corners_a_hair_apart_are_one_point() {
    // Float noise below the weld distance still matches a shared edge.
    let p = Vec3::new(1.0, 2.0, 3.0);
    assert_eq!(key(p), key(Vec3::new(1.0 + WELD_M / 4.0, 2.0, 3.0)));
    assert_ne!(key(p), key(Vec3::new(1.0 + WELD_M * 2.0, 2.0, 3.0)));
}

#[test]
fn edges_with_no_run_on_the_ground_are_not_probed() {
    // A vertical edge has no direction across it on the ground.
    let ground = surface(vec![square("1ROAD", 0.0, 0.0)]);
    let a = Vec3::new(5.0, 0.0, 5.0);
    let edge = (a, Vec3::new(5.0, 1.0, 5.0), Vec3::new(6.0, 0.0, 5.0));
    assert_eq!(probe(&ground, edge), None);
}

#[test]
fn one_error_names_the_count_the_worst_step_and_where() {
    // No gaps, no finding; otherwise the biggest step is quoted.
    assert_eq!(report(&[]), None);
    let small = Gap {
        at: Vec3::new(1.0, 0.0, 2.0),
        step_m: 0.1,
    };
    let big = Gap {
        at: Vec3::new(30.0, 0.0, -4.0),
        step_m: 0.5,
    };
    let finding = report(&[small, big]).unwrap();
    assert_eq!(finding.severity, Severity::Error);
    assert!(finding.message.contains("2 gap(s)"), "{}", finding.message);
    assert!(
        finding
            .message
            .contains("up to 0.50 m (near x 30.0, z -4.0)")
    );
}

#[test]
fn the_exported_oval_passes_and_a_raised_mesh_fails() {
    // The core's oval meets its grass; lift one grass mesh and the check sees the step.
    let fx = Fixture::oval("oval");
    assert!(fx.run(&GroundGaps).is_empty());
    assert!(!GroundGaps.description().is_empty() && GroundGaps.id() == "ground-gaps");
    fx.edit_kn5("oval.kn5", |kn5| {
        let mut nodes = kn5.root.walk().into_iter().cloned().collect::<Vec<_>>();
        nodes.retain(|n| crate::road_surface::is_road_mesh(&n.name));
        let mut lift = stb_core::kn5::IDENTITY;
        lift[13] = 0.4;
        let mut raised = Node::dummy("raised", lift);
        raised.children = nodes;
        kn5.root
            .children
            .retain(|n| !crate::road_surface::is_road_mesh(&n.name));
        kn5.root.children.push(raised);
    });
    assert!(mentions(&fx.errors(&GroundGaps), "up to 0.40 m"));
}
