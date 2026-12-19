//! Unit tests for the parent module.
use super::*;
use crate::kn5::NodeKind;
use crate::scenery::custom::{CustomImage, CustomMaterial, CustomMesh, MeshPart, natural_size};
use crate::texture::encode_png;
use std::sync::Arc;

/// A flat collision square from -100 to 100 m, 3 m up, as the scene's ground.
fn ground() -> SurfaceProbe {
    let corner = |x: f32, z: f32| Vertex {
        position: [x, 3.0, z],
        normal: [0.0, 1.0, 0.0],
        ..Vertex::default()
    };
    let vertices = vec![
        corner(-100.0, -100.0),
        corner(100.0, -100.0),
        corner(-100.0, 100.0),
        corner(100.0, 100.0),
    ];
    let root = Node {
        children: vec![Node::mesh(
            "1GRASS",
            ground_mesh(vertices, vec![0, 2, 1, 1, 2, 3], 0),
        )],
        ..Node::default()
    };
    SurfaceProbe::from_nodes([&root], crate::kn5::probe::is_ground_mesh)
}

/// Two triangles in two parts: the first a flat colour, the second with an image.
fn asset() -> CustomAsset {
    let png = encode_png(&Image::new(2, 2, vec![200; 16]).unwrap()).unwrap();
    let mesh = CustomMesh {
        name: "m".into(),
        positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 1.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0]; 3],
        parts: vec![
            MeshPart {
                material: 0,
                indices: vec![0, 1, 2],
            },
            MeshPart {
                material: 1,
                indices: vec![2, 1, 0],
            },
        ],
        materials: vec![
            CustomMaterial {
                name: "red".into(),
                colour: [1.0, 0.0, 0.0],
                image: None,
            },
            CustomMaterial {
                name: "pic".into(),
                colour: [1.0; 3],
                image: Some(0),
            },
        ],
        images: vec![CustomImage {
            name: "p.png".into(),
            png,
        }],
    };
    CustomAsset {
        id: "a1".into(),
        mesh: Arc::new(mesh),
    }
}

/// A custom item at the origin, of the mesh's own size.
fn item(asset: &CustomAsset, collides: bool) -> Structure {
    let mut s = Structure::new("s7", StructureKind::Custom, 0.0, 0.0);
    let size = natural_size(&asset.mesh);
    (s.width_m, s.depth_m, s.height_m) = (size.width_m, size.depth_m, size.height_m);
    s.asset = Some(asset.id.clone());
    s.collides = collides;
    s
}

/// The names of the mesh nodes under `kn5`'s root.
fn names(kn5: &Kn5) -> Vec<&str> {
    kn5.root
        .children
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::Mesh(_)))
        .map(|n| n.name.as_str())
        .collect()
}

#[test]
fn each_part_is_a_graphics_only_mesh_even_when_the_item_collides() {
    let (asset, mut kn5) = (asset(), Kn5::default());
    let s = item(&asset, true);
    add_custom(&mut kn5, &[s], &[asset], &ground(), 1000);
    assert_eq!(names(&kn5), ["STRUCT_custom_s7_1", "STRUCT_custom_s7_2"]);
    assert!(!names(&kn5).iter().any(|n| n.contains("WALL")));
}

#[test]
fn materials_and_textures_are_made_once_per_mesh_material() {
    let (asset, mut kn5) = (asset(), Kn5::default());
    let mut second = item(&asset, false);
    second.id = "s8".into();
    let both = [item(&asset, false), second];
    add_custom(&mut kn5, &both, &[asset], &ground(), 1000);
    assert_eq!(kn5.materials.len(), 2);
    assert_eq!(kn5.textures.len(), 2);
    assert_eq!(kn5.materials[0].name, "custom_a1_0");
    assert_eq!(kn5.materials[1].samplers[0].texture, "custom_a1_1.dds");
    assert_eq!(names(&kn5).len(), 4);
}

#[test]
fn the_base_stands_on_the_ground() {
    let (asset, mut kn5) = (asset(), Kn5::default());
    let s = item(&asset, false);
    add_custom(&mut kn5, &[s], &[asset], &ground(), 1000);
    let NodeKind::Mesh(mesh) = &kn5.root.children[0].kind else {
        panic!("a mesh");
    };
    let lowest = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min);
    // The ground is 3 m up and an item sinks a little into it.
    assert!((f64::from(lowest) - (3.0 - crate::scenery::STRUCTURE_SINK_M)).abs() < 1e-4);
}

#[test]
fn items_without_a_mesh_or_ground_or_of_other_kinds_add_nothing() {
    let (asset, mut kn5) = (asset(), Kn5::default());
    let mut lost = item(&asset, false);
    lost.asset = Some("a9".into());
    let mut far = item(&asset, false);
    far.x = 5000.0;
    let cone = Structure::new("s9", StructureKind::Cone, 0.0, 0.0);
    add_custom(&mut kn5, &[lost, far, cone], &[asset], &ground(), 1000);
    assert!(kn5.root.children.is_empty());
}

#[test]
fn a_big_part_is_cut_under_the_vertex_limit() {
    let part = PlacedPart {
        material: 0,
        positions: (0..9).map(|i| [i as f32, 0.0, 0.0]).collect(),
        normals: vec![[0.0, 1.0, 0.0]; 9],
        uvs: vec![[0.0, 0.0]; 9],
        indices: (0..9).collect(),
    };
    let pieces = chunks(&part, 4);
    assert_eq!(pieces.len(), 3);
    assert!(pieces.iter().all(|(v, i)| v.len() <= 4 && i.len() == 3));
    assert!(
        chunks(
            &PlacedPart {
                indices: Vec::new(),
                ..part
            },
            4
        )
        .is_empty()
    );
}

#[test]
fn names_and_flat_patches() {
    assert_eq!(material_name("a2", 3), "custom_a2_3");
    let patch = flat([1.0, 0.5, 2.0]);
    assert_eq!(patch.rgba()[..4], [255, 128, 255, 255]);
}

#[test]
fn channels_are_clamped_bytes_and_pieces_fill_up_to_the_limit() {
    assert_eq!([channel(-1.0), channel(0.5), channel(2.0)], [0, 128, 255]);
    assert!(!is_full(2, 2, 4));
    assert!(is_full(3, 2, 4));
}
