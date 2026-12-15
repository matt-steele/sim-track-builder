use super::*;
use crate::testing::{Fixture, mentions, mesh};
use stb_core::kn5::Node;

#[test]
fn the_exported_oval_passes() {
    // The exporter splits the road into chunks under the limit.
    assert!(Fixture::oval("oval").run(&VertexLimit).is_empty());
}

#[test]
fn an_oversized_mesh_in_the_file_is_named() {
    // Hand-write a mesh one vertex over the limit; the reader refuses it and we name it.
    let fx = Fixture::oval("oval");
    let bytes = fx.read("oval.kn5");
    let mut kn5 = stb_core::kn5::read_kn5(&bytes).unwrap();
    kn5.root
        .children
        .push(Node::mesh("01ROAD_huge", mesh(MAX_MESH_VERTICES)));
    let mut out = stb_core::kn5::write_kn5(&kn5).unwrap();
    // Bump the last mesh's vertex count field past the limit by appending one vertex in place.
    let marker = b"01ROAD_huge";
    let at = out
        .windows(marker.len())
        .rposition(|w| w == marker)
        .unwrap()
        + marker.len();
    // After the name: child count (4), active (1), three flags (3), then the vertex count.
    let count_at = at + 4 + 1 + 3;
    let over = u32::try_from(MAX_MESH_VERTICES + 1).unwrap();
    out[count_at..count_at + 4].copy_from_slice(&over.to_le_bytes());
    out.splice(count_at + 4..count_at + 4, vec![0u8; 44]);
    fx.write("oval.kn5", out);
    let found = fx.errors(&VertexLimit);
    assert!(
        mentions(
            &found,
            "mesh 01ROAD_huge has over vertices; the limit is 65535"
        ),
        "{found:?}"
    );
}

#[test]
fn oversized_meshes_are_listed_with_counts() {
    // A model built in memory (the reader would refuse it) reports each mesh over the limit.
    let mut kn5 = Kn5::default();
    kn5.root.children.push(Node::mesh("ok", mesh(3)));
    kn5.root
        .children
        .push(Node::mesh("big", mesh(MAX_MESH_VERTICES + 1)));
    assert_eq!(oversized(&kn5), vec![("big", MAX_MESH_VERTICES + 1)]);
    let finding = over_limit("t.kn5", "big", Some(70_000));
    assert!(finding.message.contains("has 70000 vertices"));
}

#[test]
fn the_description_quotes_the_real_limit() {
    // The human-readable number must stay in step with the constant.
    let quoted = VertexLimit.description().replace(',', "");
    assert!(quoted.contains(&MAX_MESH_VERTICES.to_string()));
}
