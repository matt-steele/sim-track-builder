//! Tests for the land seams being a planar graph (T-239).
use super::tests::{small, v};
use super::*;

#[test]
fn seam_nodes_share_crossings_and_report_planar_segments() {
    // Two chains that cross have five vertices and four segments, none crossing.
    let chains = vec![
        vec![v(0.0, 10.0, 1.0), v(20.0, 10.0, 1.0)],
        vec![v(10.0, 0.0, 0.0), v(10.0, 20.0, 10.0)],
    ];
    let (nodes, segments) = seam_nodes(&chains);
    assert_eq!(nodes.len(), 5);
    assert_eq!(segments.len(), 4);
    assert!(nodes.iter().all(|n| n.seam));
}

#[test]
fn a_seam_beside_a_longer_one_does_not_panic() {
    // T-239: a piece 0.4 mm from a longer seam made spade's constraint splitting panic.
    let sources = LandSources {
        seams: vec![
            vec![v(0.0, 0.0, 0.0), v(30.0, 0.0, 0.0)],
            vec![v(10.0, 0.0004, 0.0), v(11.0, 0.0004, 0.0)],
            vec![v(10.5, -0.0004, 0.0), v(12.0, 0.0004, 0.0)],
        ],
        holes: vec![],
        decks: vec![],
    };
    assert!(build_land(&sources, &Landform::new(&[]), &small()).is_ok());
}
