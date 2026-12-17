//! Unit tests for the rendered preview.

use super::*;
use crate::kn5::{Mesh, Node};

/// A vertex at `(x, y, z)` with the given normal.
fn vertex(x: f32, y: f32, z: f32, normal: [f32; 3]) -> Vertex {
    Vertex {
        position: [x, y, z],
        normal,
        ..Vertex::default()
    }
}

/// A mesh of one flat square from `(0, 0)` to `(side, side)` at `y`, facing up.
fn square(side: f32, y: f32) -> Mesh {
    let up = [0.0, 1.0, 0.0];
    Mesh {
        cast_shadows: false,
        visible: true,
        transparent: false,
        vertices: vec![
            vertex(0.0, y, 0.0, up),
            vertex(side, y, 0.0, up),
            vertex(side, y, side, up),
            vertex(0.0, y, side, up),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        material: 0,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center: [0.0; 3],
        bounds_radius: 0.0,
        renderable: true,
    }
}

/// A 10 px view of a 10 m square at one pixel per metre.
fn view() -> MapView {
    MapView {
        px_per_m: 1.0,
        origin_x: 0.0,
        origin_z: 0.0,
        width_px: 10,
        height_px: 10,
    }
}

/// A scene holding the named meshes.
fn scene(meshes: Vec<(&str, Mesh)>) -> Kn5 {
    let mut kn5 = Kn5::default();
    for (name, mesh) in meshes {
        kn5.root.children.push(Node::mesh(name, mesh));
    }
    kn5
}

/// The RGBA of pixel `(x, y)` of a 10 px wide image.
fn pixel(image: &Image, x: usize, y: usize) -> [u8; 4] {
    let at = (y * 10 + x) * 4;
    image.rgba()[at..at + 4].try_into().unwrap()
}

#[test]
fn colour_for_reads_the_surface_key_after_the_physics_id() {
    // Digits are skipped, the key decides, and non-surfaces have no colour.
    assert_eq!(colour_for("01ROAD1"), Some([84, 86, 90]));
    assert_eq!(colour_for("1GRASS"), Some([78, 118, 62]));
    assert_eq!(colour_for("02WALL3"), Some([168, 168, 160]));
    assert_eq!(colour_for("MARKS4"), Some([236, 236, 228]));
    assert_eq!(colour_for("AC_START_0"), None);
    assert_eq!(colour_for("tree_card"), None);
}

#[test]
fn shade_is_one_on_flat_ground_and_clamped_on_slopes() {
    // Flat is the reference; facing the sun brightens to the cap, away darkens to the floor.
    assert!((shade([0.0, 1.0, 0.0]) - 1.0).abs() < 1e-5);
    assert!((shade(SUN) - SHADE_RANGE.1).abs() < 1e-5);
    assert!((shade(SUN.map(|c| -c)) - SHADE_RANGE.0).abs() < 1e-5);
}

#[test]
fn face_normal_averages_and_falls_back_to_up() {
    // Equal and opposite normals cancel, so the face points up; others average.
    let a = vertex(0.0, 0.0, 0.0, [0.0, 1.0, 0.0]);
    let b = vertex(0.0, 0.0, 0.0, [1.0, 0.0, 0.0]);
    let neg = vertex(0.0, 0.0, 0.0, [-1.0, 0.0, 0.0]);
    let n = face_normal(&[&a, &a, &a]);
    assert!((n[1] - 1.0).abs() < 1e-5);
    assert_eq!(
        face_normal(&[&b, &neg, &vertex(0.0, 0.0, 0.0, [0.0; 3])]),
        [0.0, 1.0, 0.0]
    );
}

#[test]
fn draws_surfaces_in_their_colour_over_the_background() {
    // A road square covers the top-left; the rest stays background.
    let image = draw_preview(&scene(vec![("01ROAD1", square(5.0, 0.0))]), &view());
    assert_eq!(pixel(&image, 2, 2), [84, 86, 90, 255]);
    assert_eq!(pixel(&image, 8, 8), BACKGROUND);
}

#[test]
fn the_highest_surface_wins_whatever_the_draw_order() {
    // A kerb 10 cm above the road shows through, drawn before or after it.
    for order in [
        [("1ROAD", 0.0), ("1KERB", 0.1)],
        [("1KERB", 0.1), ("1ROAD", 0.0)],
    ] {
        let meshes = order.iter().map(|&(n, y)| (n, square(5.0, y))).collect();
        let image = draw_preview(&scene(meshes), &view());
        assert_eq!(pixel(&image, 2, 2), [196, 62, 52, 255]);
    }
}

#[test]
fn skips_hidden_unknown_and_degenerate_meshes() {
    // A hidden road, a tree and a zero-area triangle leave the background alone.
    let mut hidden = square(5.0, 0.0);
    hidden.visible = false;
    let mut flat = square(5.0, 0.0);
    flat.vertices.iter_mut().for_each(|v| v.position[0] = 1.0);
    let mut stray = square(5.0, 0.0);
    stray.indices = vec![0, 1, 99];
    let kn5 = scene(vec![
        ("1ROAD", hidden),
        ("tree", square(5.0, 0.0)),
        ("1ROAD", flat),
        ("1ROAD", stray),
    ]);
    assert_eq!(pixel(&draw_preview(&kn5, &view()), 2, 2), BACKGROUND);
}

#[test]
fn clips_triangles_that_leave_the_image() {
    // A road far larger than the view fills it without panicking.
    let image = draw_preview(&scene(vec![("1ROAD", square(500.0, 0.0))]), &view());
    assert_eq!(pixel(&image, 9, 9), [84, 86, 90, 255]);
}
