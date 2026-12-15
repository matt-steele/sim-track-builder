//! Round-trip and robustness tests for the `.kn5` reader and writer.

use super::model::IDENTITY;
use super::*;

/// A small file with one texture, one material, a dummy and a triangle mesh.
fn sample() -> Kn5 {
    // One material sampling one texture.
    let material = Material {
        name: "road".into(),
        shader: "ksPerPixel".into(),
        blend_mode: 0,
        alpha_tested: false,
        depth_mode: 0,
        properties: vec![MaterialProperty::scalar("ksDiffuse", 0.8)],
        samplers: vec![Sampler {
            name: "txDiffuse".into(),
            slot: 0,
            texture: "road.dds".into(),
        }],
    };
    // One triangle facing up.
    let vertex = |x: f32, z: f32| Vertex {
        position: [x, 0.0, z],
        normal: [0.0, 1.0, 0.0],
        uv: [x, z],
        tangent: [1.0, 0.0, 0.0],
    };
    let mesh = Mesh {
        cast_shadows: false,
        visible: true,
        transparent: false,
        vertices: vec![vertex(0.0, 0.0), vertex(1.0, 0.0), vertex(0.0, 1.0)],
        indices: vec![0, 1, 2],
        material: 0,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center: [0.3, 0.0, 0.3],
        bounds_radius: 0.8,
        renderable: true,
    };
    // Root dummy holding a gameplay dummy and the mesh.
    let mut root = Node::dummy("root", IDENTITY);
    root.children.push(Node::dummy("AC_START_0", IDENTITY));
    root.children.push(Node::mesh("1ROAD", mesh));
    let texture = Texture {
        kind: 1,
        name: "road.dds".into(),
        data: vec![1, 2, 3, 4],
    };
    Kn5 {
        textures: vec![texture],
        materials: vec![material],
        root,
    }
}

#[test]
fn round_trips() {
    // Writing then reading gives back the same model.
    let kn5 = sample();
    let bytes = write_kn5(&kn5).unwrap();
    assert_eq!(read_kn5(&bytes).unwrap(), kn5);
}

#[test]
fn writes_version_6_header() {
    // Magic, version 6 and the extra zero int.
    let bytes = write_kn5(&sample()).unwrap();
    assert_eq!(&bytes[..6], b"sc6969");
    assert_eq!(&bytes[6..14], &[6, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn rejects_every_truncation() {
    // Cutting the file at any byte must give an error, never a panic or a bogus model.
    let bytes = write_kn5(&sample()).unwrap();
    for len in 0..bytes.len() {
        assert!(read_kn5(&bytes[..len]).is_err(), "accepted {len} bytes");
    }
}

#[test]
fn rejects_trailing_bytes_and_bad_magic() {
    // Extra bytes after the tree, and a wrong header, are both errors.
    let mut bytes = write_kn5(&sample()).unwrap();
    bytes.push(0);
    assert_eq!(read_kn5(&bytes), Err(Kn5Error::TrailingBytes(1)));
    bytes[0] = b'x';
    assert_eq!(read_kn5(&bytes), Err(Kn5Error::BadMagic));
}

#[test]
fn refuses_meshes_over_the_vertex_limit() {
    // u16 indices can only address 65,535 vertices.
    let mut kn5 = sample();
    if let NodeKind::Mesh(mesh) = &mut kn5.root.children[1].kind {
        mesh.vertices = vec![Vertex::default(); MAX_MESH_VERTICES + 1];
    }
    assert_eq!(
        write_kn5(&kn5),
        Err(Kn5Error::TooManyVertices("1ROAD".into()))
    );
}

#[test]
fn rejects_negative_counts() {
    // A negative texture count right after the header is a bad count, not a huge allocation.
    let mut bytes = write_kn5(&sample()).unwrap();
    bytes[14..18].copy_from_slice(&(-1i32).to_le_bytes());
    assert_eq!(read_kn5(&bytes), Err(Kn5Error::BadCount("texture")));
}

#[test]
fn rejects_skinned_meshes_and_bad_strings() {
    // Node type 3 (skinned mesh) is reported as unsupported.
    let kn5 = Kn5::default();
    let mut bytes = write_kn5(&kn5).unwrap();
    bytes[22..26].copy_from_slice(&3i32.to_le_bytes());
    assert_eq!(read_kn5(&bytes), Err(Kn5Error::UnsupportedNode(3)));
    // An invalid UTF-8 name byte is reported as a bad string.
    let mut kn5 = Kn5::default();
    kn5.root.name = "a".into();
    let mut bytes = write_kn5(&kn5).unwrap();
    bytes[30] = 0xff;
    assert_eq!(read_kn5(&bytes), Err(Kn5Error::BadString));
}

#[test]
fn errors_describe_themselves() {
    // Every error variant has a readable message that names the problem.
    let cases = [
        (Kn5Error::UnexpectedEnd(7), "byte 7"),
        (Kn5Error::BadMagic, "sc6969"),
        (Kn5Error::BadCount("vertex"), "vertex"),
        (Kn5Error::UnsupportedNode(3), "type 3"),
        (Kn5Error::BadString, "UTF-8"),
        (Kn5Error::TrailingBytes(2), "2 unread"),
        (Kn5Error::TooManyVertices("1ROAD".into()), "1ROAD"),
    ];
    for (err, needle) in cases {
        assert!(err.to_string().contains(needle), "{err}");
    }
}

#[test]
fn walks_the_tree_depth_first() {
    // Root first, then each child subtree in order.
    let mut root = Node::default();
    let mut a = Node::dummy("a", IDENTITY);
    a.children.push(Node::dummy("a1", IDENTITY));
    root.children.extend([a, Node::dummy("b", IDENTITY)]);
    let names: Vec<_> = root.walk().iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["", "a", "a1", "b"]);
}

#[test]
fn default_node_is_an_active_identity_dummy() {
    // The default root is what an empty file holds.
    let node = Node::default();
    assert!(node.active);
    assert_eq!(node.kind, NodeKind::Dummy { matrix: IDENTITY });
}
