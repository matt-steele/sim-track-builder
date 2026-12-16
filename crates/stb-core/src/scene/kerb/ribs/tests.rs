//! Unit tests for the rib meshes.
use super::*;
use crate::kerb::{KerbProfile, Ribs};
use crate::pit::Side;
use crate::scene::kerb::kerb_meshes;
use crate::scene::kerb::kerb_nodes;
use crate::scene::kerb::tests::{LIMIT, bands, oval, span};

/// A 10 m flat kerb on the left with `ribs`.
fn ribbed(ribs: Ribs) -> (Centreline, KerbBands) {
    let line = oval();
    let mut kerb = span(Side::Left, 100.0, 10.0, KerbProfile::Flat);
    kerb.shape = kerb.shape.with_ribs(Some(ribs));
    let kerbs = bands(&line, vec![kerb]);
    (line, kerbs)
}

#[test]
fn ribs_repeat_by_their_spacing_while_they_fit() {
    let (_, kerbs) = ribbed(Ribs {
        height_m: 0.02,
        width_m: 0.2,
        spacing_m: 1.0,
    });
    // Starts at 0, 1, ..., 9 and the last ends at 9.2 within the 10 m: ten ribs.
    assert_eq!(rib_stretches(&kerbs.spans[0]).len(), 10);
    let (first, _) = rib_stretches(&kerbs.spans[0])[0];
    assert_eq!(first, 100.0);
    // A kerb with no ribs, or one shorter than a rib, has none.
    let plain = span(Side::Left, 0.0, 10.0, KerbProfile::Flat);
    assert!(rib_stretches(&plain).is_empty());
    let mut short = ribbed(Ribs::default()).1.spans[0].clone();
    short.length_m = 0.05;
    assert!(rib_stretches(&short).is_empty());
}

#[test]
fn ribs_stand_their_height_above_the_kerb_and_face_outward() {
    let ribs = Ribs::default();
    let (line, kerbs) = ribbed(ribs);
    let base = kerb_meshes(&line, &kerbs, 4, LIMIT);
    // The smooth kerb mesh, then the ribs' meshes (one, a handful of ribs).
    assert!(base.len() >= 2);
    let rib = rib_meshes(&line, &kerbs, 4, LIMIT);
    assert_eq!(rib.len(), 1);
    assert_eq!(rib[0].material, 4);
    // A flat kerb is level with the road, so the tops are `height` above its vertices.
    let highest = |m: &Mesh| {
        m.vertices
            .iter()
            .map(|v| v.position[1])
            .fold(f32::MIN, f32::max)
    };
    let kerb_top = highest(&base[0]);
    assert!((f64::from(highest(&rib[0]) - kerb_top) - ribs.height_m).abs() < 5e-3);
    // Every triangle faces the way its vertices' normals point.
    for tri in rib[0].indices.chunks(3) {
        let v = |i: usize| rib[0].vertices[usize::from(tri[i])];
        let [p0, p1, p2] = [0, 1, 2].map(|i| v(i).position.map(f64::from));
        let n = [
            (p1[1] - p0[1]) * (p2[2] - p0[2]) - (p1[2] - p0[2]) * (p2[1] - p0[1]),
            (p1[2] - p0[2]) * (p2[0] - p0[0]) - (p1[0] - p0[0]) * (p2[2] - p0[2]),
            (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p1[1] - p0[1]) * (p2[0] - p0[0]),
        ];
        let face: f64 = (0..3).map(|c| n[c] * f64::from(v(0).normal[c])).sum();
        assert!(face > 0.0, "{tri:?}");
    }
}

#[test]
fn right_kerbs_get_ribs_too_and_smooth_kerbs_none() {
    let line = oval();
    let mut right = span(Side::Right, 50.0, 5.0, KerbProfile::Rounded);
    right.shape = right.shape.with_ribs(Some(Ribs::default()));
    let kerbs = bands(&line, vec![right]);
    assert_eq!(rib_meshes(&line, &kerbs, 0, LIMIT).len(), 1);
    let smooth = bands(
        &line,
        vec![span(Side::Right, 50.0, 5.0, KerbProfile::Rounded)],
    );
    assert!(rib_meshes(&line, &smooth, 0, LIMIT).is_empty());
}

#[test]
fn many_ribs_split_under_the_vertex_limit() {
    let (line, kerbs) = ribbed(Ribs::default());
    let limit = 400;
    let meshes = rib_meshes(&line, &kerbs, 0, limit);
    assert!(meshes.len() > 1);
    assert!(meshes.iter().all(|m| m.vertices.len() <= limit));
}

#[test]
fn only_the_wider_of_two_overlapping_kerbs_shows_its_ribs() {
    let line = oval();
    let mut narrow = span(Side::Left, 100.0, 10.0, KerbProfile::Flat);
    narrow.shape = narrow.shape.with_ribs(Some(Ribs::default()));
    let mut wide = span(Side::Left, 100.0, 10.0, KerbProfile::Flat);
    wide.width_m = 2.0;
    let kerbs = bands(&line, vec![narrow, wide]);
    assert!(rib_meshes(&line, &kerbs, 0, LIMIT).is_empty());
}

#[test]
fn ribs_are_in_the_export_nodes_and_the_preview_meshes() {
    let (line, kerbs) = ribbed(Ribs::default());
    let plain = kerb_meshes(&line, &kerbs, 5, LIMIT);
    let mut counter = 0;
    let nodes = kerb_nodes(&line, &kerbs, 5, LIMIT, &mut counter);
    assert_eq!(nodes.len(), plain.len());
    assert!(plain.len() >= 2);
}
