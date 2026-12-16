//! Unit tests for the pit lane paint in the `.kn5`.
use super::*;
use crate::kn5::probe::is_ground_mesh;
use crate::kn5::{NodeKind, read_kn5, write_kn5};
use crate::mesh::{RibbonSpec, ribbon_meshes};
use crate::track::{Centreline, Frame};

/// A flat quad `size` metres square at height `y`, corners going round it.
fn quad(x: f64, y: f64, size: f64) -> PaintQuad {
    [
        Vec3::new(x, y, 0.0),
        Vec3::new(x + size, y, 0.0),
        Vec3::new(x + size, y, size),
        Vec3::new(x, y, size),
    ]
}

/// The up-component of triangle `i` of `mesh`'s geometric normal, as `.kn5` front faces read it.
fn normal_y(mesh: &Mesh, i: usize) -> f32 {
    let corner = |k: usize| mesh.vertices[mesh.indices[i * 3 + k] as usize].position;
    let (first, second, third) = (corner(0), corner(1), corner(2));
    // The y component of (b - a) x (c - a).
    (second[2] - first[2]) * (third[0] - first[0]) - (second[0] - first[0]) * (third[2] - first[2])
}

#[test]
fn paint_textures_and_materials_are_named_by_colour() {
    assert_eq!(paint_texture_name(Paint::Yellow), "paint_yellow.dds");
    assert_eq!(paint_material(Paint::White).name, "paint_white");
    let image = paint_image(Paint::Yellow, 4);
    assert_eq!((image.width(), image.height()), (4, 4));
    assert_eq!(&image.rgba()[..4], &YELLOW_RGBA);
    assert_ne!(
        paint_image(Paint::White, 4).rgba(),
        paint_image(Paint::Yellow, 4).rgba()
    );
}

#[test]
fn a_quad_becomes_two_up_facing_triangles_whichever_way_it_was_wound() {
    let forward = quad(0.0, 1.0, 2.0);
    let mut backward = forward;
    backward.reverse();
    let road_facing = {
        // A road's own triangle, to take the engine's winding from.
        let line = Centreline::new(
            (0..4)
                .map(|i| {
                    Frame::flat(
                        Vec3::new(f64::from(i), 0.0, 0.0),
                        Vec3::new(1.0, 0.0, 0.0),
                        f64::from(i),
                        1.0,
                        1.0,
                    )
                })
                .collect(),
            4.0,
        )
        .unwrap();
        let range = |_: &Frame| (-1.0, 1.0);
        let spec = RibbonSpec {
            lateral_range: &range,
            uv: &crate::mesh::TiledUv {
                along_m: 1.0,
                across_m: 1.0,
            },
            strips: 1,
            material: 0,
            max_vertices: 100,
        };
        normal_y(&ribbon_meshes(&line, &spec).unwrap()[0], 0)
    };
    for q in [forward, backward] {
        let mesh = quads_mesh(&[q], 3);
        assert_eq!(
            (mesh.vertices.len(), mesh.indices.len(), mesh.material),
            (4, 6, 3)
        );
        // Both triangles face the way the road's do.
        assert!(normal_y(&mesh, 0) * road_facing > 0.0);
        assert!(normal_y(&mesh, 1) * road_facing > 0.0);
        assert!(mesh.vertices.iter().all(|v| v.normal == [0.0, 1.0, 0.0]));
    }
}

#[test]
fn only_the_colours_used_get_a_material_and_meshes_stay_under_the_limit() {
    let paint = PitPaint {
        yellow: vec![],
        white: (0..10)
            .map(|i| quad(f64::from(i) * 3.0, 0.0, 1.0))
            .collect(),
    };
    // Eight vertices a mesh: two quads each, so five meshes.
    let (nodes, materials, textures) = paint_parts(&paint, 7, 8);
    assert_eq!((materials.len(), textures.len(), nodes.len()), (1, 1, 5));
    assert_eq!(materials[0].name, "paint_white");
    let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["MARKS1", "MARKS2", "MARKS3", "MARKS4", "MARKS5"]);
    for node in &nodes {
        let NodeKind::Mesh(mesh) = &node.kind else {
            panic!("not a mesh")
        };
        assert_eq!(mesh.material, 7);
        assert!(mesh.vertices.len() <= 8);
        // Visual only: AC reads no physics id here.
        assert!(!is_ground_mesh(&node.name));
    }
}

#[test]
fn both_colours_get_their_own_material_in_order() {
    let paint = PitPaint {
        yellow: vec![quad(0.0, 0.0, 1.0)],
        white: vec![quad(5.0, 0.0, 1.0)],
    };
    let (nodes, materials, _) = paint_parts(&paint, 4, 100);
    assert_eq!(materials[0].name, "paint_yellow");
    assert_eq!(materials[1].name, "paint_white");
    let material = |n: &Node| match &n.kind {
        NodeKind::Mesh(m) => m.material,
        NodeKind::Dummy { .. } => -1,
    };
    assert_eq!((material(&nodes[0]), material(&nodes[1])), (4, 5));
}

#[test]
fn adding_paint_appends_to_a_kn5_that_still_reads_back() {
    let mut kn5 = Kn5::default();
    add_paint(&mut kn5, &PitPaint::default(), 100);
    assert!(kn5.materials.is_empty() && kn5.root.children.is_empty());
    let paint = PitPaint {
        yellow: vec![quad(0.0, 0.0, 1.0)],
        white: vec![],
    };
    add_paint(&mut kn5, &paint, 100);
    assert_eq!(
        (
            kn5.materials.len(),
            kn5.textures.len(),
            kn5.root.children.len()
        ),
        (1, 1, 1)
    );
    let back = read_kn5(&write_kn5(&kn5).unwrap()).unwrap();
    assert_eq!(back.textures[0].name, "paint_yellow.dds");
}

#[test]
fn paint_meshes_list_each_colours_meshes_in_material_zero() {
    let paint = PitPaint {
        yellow: vec![quad(0.0, 0.0, 1.0)],
        white: (0..3).map(|i| quad(f64::from(i) * 3.0, 0.0, 1.0)).collect(),
    };
    // Eight vertices a mesh: the white quads take two meshes.
    let meshes = paint_meshes(&paint, 8);
    let colours: Vec<Paint> = meshes.iter().map(|(c, _)| *c).collect();
    assert_eq!(colours, [Paint::Yellow, Paint::White, Paint::White]);
    assert!(meshes.iter().all(|(_, m)| m.material == 0));
    assert!(paint_meshes(&PitPaint::default(), 8).is_empty());
}

#[test]
fn white_paint_is_grainy_and_yellow_is_solid() {
    let white = paint_image(Paint::White, PAINT_TEXTURE_SIDE);
    let pixels: Vec<&[u8]> = white.rgba().chunks(4).collect();
    // Most of white is the paint itself; some pixels are darker grains, never above it.
    let plain = pixels.iter().filter(|p| **p == WHITE_RGBA).count();
    assert!(plain * 2 > pixels.len() && plain < pixels.len());
    assert!(pixels.iter().all(|p| p[0] <= WHITE_RGBA[0] && p[3] == 255));
    assert!(pixels.iter().any(|p| p[0] < WHITE_RGBA[0] - 10));
    // The same every time.
    assert_eq!(white, paint_image(Paint::White, PAINT_TEXTURE_SIDE));
    let yellow = paint_image(Paint::Yellow, PAINT_TEXTURE_SIDE);
    assert!(yellow.rgba().chunks(4).all(|p| p == YELLOW_RGBA));
}

#[test]
fn texture_coordinates_count_repeats_along_each_side() {
    // A quad 1 m by 0.25 m: two repeats by half a repeat.
    let q = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.25),
        Vec3::new(0.0, 0.0, 0.25),
    ];
    let mesh = quads_mesh(&[q], 0);
    let uvs: Vec<[f32; 2]> = mesh.vertices.iter().map(|v| v.uv).collect();
    assert!(uvs.contains(&[0.0, 0.0]) && uvs.contains(&[2.0, 0.5]));
}
