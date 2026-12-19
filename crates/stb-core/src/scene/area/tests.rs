//! Unit tests for the parent module.
use super::*;
use crate::ground::test_support::rectangle;
use crate::ground::{GroundVertex, ground_mesh};
use crate::kn5::NodeKind;

/// The ground under one area: a level rectangle `w` by `h` metres, of `surface`.
fn ground(w: f64, h: f64, surface: SurfaceKind) -> GroundMesh {
    ground_mesh(&[rectangle("a", (0.0, 0.0, w, h), 0, surface, &|_, _| 1.5)]).unwrap()
}

#[test]
fn each_kind_exports_as_its_own_surface() {
    assert_eq!(area_surface(SurfaceKind::Asphalt), Surface::Runoff);
    assert_eq!(area_surface(SurfaceKind::Gravel), Surface::Gravel);
    assert_eq!(area_surface(SurfaceKind::Grass), Surface::Grass);
    assert_eq!(area_surface(SurfaceKind::Sand), Surface::Sand);
}

#[test]
fn vertices_go_to_world_space_facing_up() {
    // North is -Z in world space, and height is Y.
    let mesh = ground(10.0, 6.0, SurfaceKind::Gravel);
    let world = positions(&mesh);
    let v = mesh.vertices[0];
    assert_eq!(world[0], Vec3::new(v.x, 1.5, -v.y));
    // Counter-clockwise plan triangles face up in world space.
    assert!(
        normals(&mesh, &world)
            .iter()
            .all(|n| (n.y - 1.0).abs() < 1e-9)
    );
    let out = vertex(Vec3::new(20.0, 1.0, -30.0), UP);
    assert_eq!(out.uv, [2.0, -3.0]);
    assert_eq!(out.tangent, [1.0, 0.0, 0.0]);
}

#[test]
fn a_tilted_mesh_has_tilted_normals() {
    // Rising 1 m per metre east: the normal leans west.
    let mesh = GroundMesh {
        vertices: vec![
            GroundVertex {
                x: 0.0,
                y: 0.0,
                height_m: 0.0,
            },
            GroundVertex {
                x: 1.0,
                y: 0.0,
                height_m: 1.0,
            },
            GroundVertex {
                x: 0.0,
                y: 1.0,
                height_m: 0.0,
            },
        ],
        fixed: vec![true; 3],
        triangles: vec![[0, 1, 2]],
        surfaces: vec![SurfaceKind::Sand],
    };
    let n = normals(&mesh, &positions(&mesh))[0];
    assert!(n.x < -0.7 && n.y > 0.7);
}

#[test]
fn triangles_group_by_surface_and_chunk() {
    // A 250 m strip spans three chunks along x.
    let mesh = ground(250.0, 10.0, SurfaceKind::Asphalt);
    let groups = groups(&mesh);
    let keys: Vec<_> = groups.keys().copied().collect();
    assert_eq!(
        keys,
        vec![
            (Surface::Runoff, 0, 0),
            (Surface::Runoff, 1, 0),
            (Surface::Runoff, 2, 0)
        ]
    );
    assert_eq!(
        groups.values().map(Vec::len).sum::<usize>(),
        mesh.triangles.len()
    );
}

#[test]
fn chunks_split_to_stay_under_the_vertex_limit() {
    let mesh = ground(40.0, 20.0, SurfaceKind::Gravel);
    let world = positions(&mesh);
    let normal = normals(&mesh, &world);
    let list: Vec<usize> = (0..mesh.triangles.len()).collect();
    let meshes = chunk_meshes(&mesh, &list, (&world, &normal), 50, 4);
    assert!(meshes.len() > 2);
    assert!(
        meshes
            .iter()
            .all(|m| m.vertices.len() <= 50 && m.material == 4)
    );
    let triangles: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
    assert_eq!(triangles, mesh.triangles.len());
    assert!(chunk_meshes(&mesh, &[], (&world, &normal), 50, 4).is_empty());
}

#[test]
fn nodes_are_named_per_surface_and_numbered_on() {
    // Gravel beside sand: sectors count per surface, numbers run on from the counter.
    let mut mesh = ground(150.0, 10.0, SurfaceKind::Gravel);
    for (t, s) in mesh.surfaces.iter_mut().enumerate() {
        if t % 2 == 0 {
            *s = SurfaceKind::Sand;
        }
    }
    let mut counter = 3;
    let mut sectors = HashMap::new();
    let nodes = mesh_nodes(
        &mesh,
        &|s| if s == Surface::Sand { 5 } else { 4 },
        &crate::mesh::PlanFrame {
            min_x: 0.0,
            min_z: 0.0,
            size_m: 100.0,
        },
        60_000,
        &mut counter,
        &mut sectors,
        Surface::Grass,
    );
    let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["01GRAVEL4", "02GRAVEL5", "01SAND6", "02SAND7"]);
    assert_eq!(counter, 7);
    // The shared sector counts carry on into the next mesh (the land).
    assert_eq!(sectors[&Surface::Gravel], 2);
    let NodeKind::Mesh(sand) = &nodes[2].kind else {
        panic!("not a mesh")
    };
    assert_eq!(sand.material, 5);
}

#[test]
fn preview_meshes_come_per_surface_under_the_limit() {
    // Two overlapping rectangles: gravel underneath, asphalt on top of part of it.
    let mesh = ground_mesh(&[
        rectangle(
            "g",
            (0.0, 0.0, 30.0, 20.0),
            1,
            SurfaceKind::Gravel,
            &|_, _| 0.0,
        ),
        rectangle(
            "a",
            (0.0, 0.0, 30.0, 6.0),
            2,
            SurfaceKind::Asphalt,
            &|_, _| 0.0,
        ),
    ])
    .unwrap();
    let meshes = preview_meshes(&mesh, 60_000);
    let kinds: Vec<SurfaceKind> = meshes.iter().map(|m| m.0).collect();
    assert_eq!(kinds, [SurfaceKind::Asphalt, SurfaceKind::Gravel]);
    let triangles: usize = meshes.iter().map(|m| m.1.indices.len() / 3).sum();
    assert_eq!(triangles, mesh.triangles.len());
    // A small limit splits a surface into several meshes.
    let split = preview_meshes(&mesh, 40);
    assert!(split.len() > meshes.len());
    assert!(split.iter().all(|m| m.1.vertices.len() <= 40));
}

#[test]
fn grass_triangles_take_the_land_surface_they_are_asked_for() {
    // A grass mesh asked to be tarmac is named for tarmac and keeps the grass material.
    let mesh = ground(150.0, 10.0, SurfaceKind::Grass);
    let plan = crate::mesh::PlanFrame {
        min_x: 0.0,
        min_z: 0.0,
        size_m: 100.0,
    };
    let (mut counter, mut sectors) = (0, HashMap::new());
    let nodes = mesh_nodes(
        &mesh,
        &|_| 2,
        &plan,
        60_000,
        &mut counter,
        &mut sectors,
        Surface::Tarmac,
    );
    assert!(!nodes.is_empty());
    assert!(nodes.iter().all(|n| n.name.contains("TARMAC")));
}

#[test]
fn only_grass_land_casts_shadows() {
    // Grass land blocks the sun behind a hill; flat gravel stays off to avoid acne.
    for (kind, expected) in [
        (SurfaceKind::Grass, LAND_CASTS_SHADOWS),
        (SurfaceKind::Gravel, false),
    ] {
        let mesh = ground(20.0, 20.0, kind);
        let nodes = mesh_nodes(
            &mesh,
            &|_| 0,
            &crate::mesh::PlanFrame {
                min_x: 0.0,
                min_z: 0.0,
                size_m: 100.0,
            },
            60_000,
            &mut 0,
            &mut HashMap::new(),
            Surface::Grass,
        );
        assert!(!nodes.is_empty());
        for node in &nodes {
            let NodeKind::Mesh(m) = &node.kind else {
                panic!("not a mesh")
            };
            assert_eq!(m.cast_shadows, expected);
        }
    }
}
