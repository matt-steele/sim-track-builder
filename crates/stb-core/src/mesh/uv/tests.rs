//! Unit tests for the parent module.
use super::*;
use crate::kn5::Vertex;

/// A level frame at the origin heading east, 5 m each side.
fn frame() -> Frame {
    Frame::flat(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        0.0,
        5.0,
        5.0,
    )
}

/// A ribbon vertex `lateral` metres across, from a low edge at -5, `along` metres
/// in, at world `position`.
fn point(frame: &Frame, lateral: f64, along: f64, position: Vec3) -> UvPoint<'_> {
    UvPoint {
        frame,
        lateral,
        low: -5.0,
        along,
        position,
    }
}

/// A mesh with one vertex at each of `positions` and default everything else.
fn mesh(positions: &[[f32; 3]]) -> Mesh {
    Mesh {
        cast_shadows: false,
        visible: true,
        transparent: false,
        vertices: positions
            .iter()
            .map(|p| Vertex {
                position: *p,
                ..Vertex::default()
            })
            .collect(),
        indices: vec![],
        material: 0,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center: [0.0; 3],
        bounds_radius: 0.0,
        renderable: true,
    }
}

#[test]
fn tiled_uv_is_valid_only_with_positive_finite_repeats() {
    // Both repeats must be usable.
    let ok = TiledUv {
        along_m: 10.0,
        across_m: 4.0,
    };
    assert!(ok.is_valid());
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(!TiledUv { along_m: bad, ..ok }.is_valid());
        assert!(
            !TiledUv {
                across_m: bad,
                ..ok
            }
            .is_valid()
        );
    }
}

#[test]
fn tiled_uv_repeats_from_the_low_edge_and_has_one_piece() {
    // U counts repeats from the low edge, V repeats along the line.
    let tiled = TiledUv {
        along_m: 10.0,
        across_m: 5.0,
    };
    let f = frame();
    assert_eq!(tiled.piece(0.0), 0);
    assert_eq!(tiled.piece(1.0e6), 0);
    let p = point(&f, 5.0, 25.0, Vec3::new(25.0, 0.0, -5.0));
    assert_eq!(tiled.uv(&p, 0), [2.0, 2.5]);
}

#[test]
fn a_plan_frame_centres_on_the_points_box() {
    // The box from (-10, 0) to (30, 20) has its centre at (10, 10).
    let points = [Vec3::new(-10.0, 3.0, 0.0), Vec3::new(30.0, -2.0, 20.0)];
    let plan = PlanFrame::centred_on(points, 100.0);
    assert_eq!(
        plan,
        PlanFrame {
            min_x: -40.0,
            min_z: -40.0,
            size_m: 100.0
        }
    );
    // No points: centred on the origin.
    let empty = PlanFrame::centred_on(std::iter::empty(), 8.0);
    assert_eq!((empty.min_x, empty.min_z), (-4.0, -4.0));
}

#[test]
fn a_plan_frame_maps_world_x_and_z_to_u_and_v() {
    // U follows X and V follows Z, 0 to 1 across the square; height does not matter.
    let plan = PlanFrame {
        min_x: -50.0,
        min_z: 0.0,
        size_m: 100.0,
    };
    assert_eq!(plan.uv_at([-50.0, 9.0, 0.0]), [0.0, 0.0]);
    assert_eq!(plan.uv_at([0.0, -3.0, 25.0]), [0.5, 0.25]);
    assert_eq!(plan.uv_at([150.0, 0.0, 100.0]), [2.0, 1.0]);
}

#[test]
fn a_plan_frame_lays_out_every_vertex_of_a_mesh() {
    // Each vertex's UV comes from its position.
    let plan = PlanFrame {
        min_x: 0.0,
        min_z: 0.0,
        size_m: 10.0,
    };
    let mut m = mesh(&[[0.0, 0.0, 0.0], [5.0, 1.0, 10.0]]);
    plan.apply(&mut m);
    let uvs: Vec<[f32; 2]> = m.vertices.iter().map(|v| v.uv).collect();
    assert_eq!(uvs, vec![[0.0, 0.0], [0.5, 1.0]]);
}

#[test]
fn a_plan_frame_lays_out_a_ribbon_by_position() {
    // As a ribbon layout it has one piece and reads only the vertex's position.
    let plan = PlanFrame {
        min_x: 0.0,
        min_z: 0.0,
        size_m: 10.0,
    };
    let f = frame();
    assert_eq!(plan.piece(123.0), 0);
    let p = point(&f, 0.0, 99.0, Vec3::new(2.0, 0.0, 5.0));
    assert_eq!(RibbonUv::uv(&plan, &p, 0), [0.2, 0.5]);
}
