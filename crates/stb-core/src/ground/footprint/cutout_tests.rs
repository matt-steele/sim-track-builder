//! Unit tests for the cutouts of the parent module (T-212).
use super::*;
use crate::ground::test_support::rectangle;

/// A level height function.
fn level(_: f64, _: f64) -> f64 {
    0.0
}

/// The plan centroid of triangle `t` of `mesh`.
fn centre(mesh: &GroundMesh, t: [usize; 3]) -> PlanPoint {
    let [a, b, c] = t.map(|i| mesh.vertices[i]);
    ((a.x + b.x + c.x) / 3.0, (a.y + b.y + c.y) / 3.0)
}

#[test]
fn an_area_ends_on_a_cutout_and_leaves_its_inside_out() {
    // A 40 by 20 area over a level 0 m, with a 10 m square road at 3 m laid over its middle.
    let area = rectangle("a", (0.0, 0.0, 40.0, 20.0), 0, SurfaceKind::Gravel, &level);
    let road: Vec<GroundVertex> = [(15.0, 5.0), (25.0, 5.0), (25.0, 15.0), (15.0, 15.0)]
        .into_iter()
        .map(|(x, y)| GroundVertex {
            x,
            y,
            height_m: 3.0,
        })
        .collect();
    let outlines = [area, AreaOutline::cutout("road", road)];
    let mesh = triangulate(&outlines, FILL_SPACING_M).unwrap();
    // No triangle's centre lies inside the road, and every surface is the area's.
    assert!(mesh.triangles.iter().all(|&t| {
        let (x, y) = centre(&mesh, t);
        !(15.0 < x && x < 25.0 && 5.0 < y && y < 15.0)
    }));
    assert!(mesh.surfaces.iter().all(|s| *s == SurfaceKind::Gravel));
    // The road's four corners are vertices of the area at the road's height, held fixed.
    for (x, y) in [(15.0, 5.0), (25.0, 5.0), (25.0, 15.0), (15.0, 15.0)] {
        let i = mesh
            .vertices
            .iter()
            .position(|v| (v.x, v.y) == (x, y))
            .unwrap();
        assert!((mesh.vertices[i].height_m - 3.0).abs() < 1e-9);
        assert!(mesh.fixed[i]);
    }
}

#[test]
fn a_cutout_alone_makes_no_ground() {
    let road: Vec<GroundVertex> = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]
        .into_iter()
        .map(|(x, y)| GroundVertex {
            x,
            y,
            height_m: 0.0,
        })
        .collect();
    let mesh = triangulate(&[AreaOutline::cutout("road", road)], FILL_SPACING_M).unwrap();
    assert!(mesh.triangles.is_empty());
}
