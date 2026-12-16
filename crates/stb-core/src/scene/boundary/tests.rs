//! Unit tests for the parent module.
use super::*;
use crate::ground::GroundVertex;

/// A land whose vertices are the corners of the box `(x0, y0)` to `(x1, y1)`.
fn land(x0: f64, y0: f64, x1: f64, y1: f64) -> GroundMesh {
    let v = |x, y| GroundVertex {
        x,
        y,
        height_m: 0.0,
    };
    GroundMesh {
        vertices: vec![v(x0, y0), v(x1, y0), v(x1, y1), v(x0, y1)],
        ..GroundMesh::default()
    }
}

#[test]
fn bounds_are_the_land_less_its_falling_skirt() {
    let s = LAND_SKIRT_M;
    assert_eq!(
        bounds(&land(-100.0, -200.0, 300.0, 400.0)),
        Some((-100.0 + s, -200.0 + s, 300.0 - s, 400.0 - s))
    );
}

#[test]
fn an_empty_land_has_no_bounds_and_no_walls() {
    assert_eq!(bounds(&GroundMesh::default()), None);
    assert!(boundary_walls(&GroundMesh::default()).is_empty());
}

#[test]
fn side_runs_from_start_to_end_with_the_far_face_outward() {
    let wall = side((0.0, 0.0), (10.0, 0.0), (0.0, -1.0));
    let (first, last) = (wall.sections[0], wall.sections.last().unwrap());
    // Plan (x, y) is world (x, -y).
    assert_eq!((first.near.x, first.near.z), (0.0, 0.0));
    assert_eq!((last.near.x, last.near.z), (10.0, 0.0));
    // Outward is plan -y, which is world +z, one thickness beyond the face.
    let thickness = BOUNDARY_KIND.thickness_m();
    assert!((first.far.z - first.near.z - thickness).abs() < 1e-9);
    assert!((last.along_m - 10.0).abs() < 1e-9);
    assert_eq!(wall.height_m, BOUNDARY_HEIGHT_M);
    assert_eq!(wall.kind, BOUNDARY_KIND);
}

#[test]
fn side_sections_are_no_further_apart_than_the_step() {
    let wall = side((0.0, 0.0), (0.0, 50.0), (1.0, 0.0));
    for pair in wall.sections.windows(2) {
        assert!((pair[1].along_m - pair[0].along_m) <= BOUNDARY_WALL_STEP_M + 1e-9);
    }
}

#[test]
fn a_zero_length_side_still_has_two_sections() {
    assert_eq!(side((1.0, 1.0), (1.0, 1.0), (1.0, 0.0)).sections.len(), 2);
}

#[test]
fn four_walls_stand_inside_the_land_and_overlap_at_the_corners() {
    let skirt = LAND_SKIRT_M;
    let walls = boundary_walls(&land(0.0, 0.0, 200.0 + 2.0 * skirt, 100.0 + 2.0 * skirt));
    assert_eq!(walls.len(), 4);
    for wall in &walls {
        for s in &wall.sections {
            for p in [s.near, s.far] {
                // Plan x is world x; plan y is -z. Everything lies inside the box.
                assert!((skirt..=200.0 + skirt).contains(&p.x), "x {}", p.x);
                assert!((skirt..=100.0 + skirt).contains(&-p.z), "y {}", -p.z);
            }
        }
    }
    // The south wall (first) runs past the east wall's line, so the corner is closed.
    let south = &walls[0];
    let east_x = walls[1].sections[0].near.x;
    assert!(south.sections.last().unwrap().near.x > east_x);
}

#[test]
fn the_boundary_wall_is_collision_only() {
    // Every side is hidden: the land falls away past it, so it is never drawn.
    let walls = boundary_walls(&land(0.0, 0.0, 400.0, 400.0));
    assert!(walls.iter().all(|w| w.hidden));
}
