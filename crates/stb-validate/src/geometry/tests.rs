use super::*;
use crate::testing::{ai_point, mesh};

/// A translation matrix, row-major with the offset in the last row.
fn translate(x: f32, y: f32, z: f32) -> [f32; 16] {
    let mut m = IDENTITY;
    m[12..15].copy_from_slice(&[x, y, z]);
    m
}

#[test]
fn dummies_compose_their_parents() {
    // A child 1 m along X inside a parent turned 90 degrees and moved 10 m along Z.
    let mut parent = translate(0.0, 0.0, 10.0);
    parent[..3].copy_from_slice(&[0.0, 0.0, -1.0]);
    parent[8..11].copy_from_slice(&[1.0, 0.0, 0.0]);
    let mut root = Node::dummy("root", IDENTITY);
    let mut group = Node::dummy("group", parent);
    let mut holder = Node::mesh("mesh", mesh(1));
    holder
        .children
        .push(Node::dummy("AC_START_0", translate(1.0, 2.0, 0.0)));
    group.children.push(holder);
    root.children.push(group);
    let placed = placed_dummies(&root);
    let start = placed.iter().find(|p| p.name == "AC_START_0").unwrap();
    assert_eq!(start.position, Vec3::new(0.0, 2.0, 9.0));
    assert_eq!(start.forward, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(placed.len(), 3);
}

#[test]
fn identity_times_anything_is_unchanged() {
    // Matrix product sanity check.
    let m = translate(1.0, 2.0, 3.0);
    assert_eq!(multiply(&IDENTITY, &m), m);
    assert_eq!(row(&m, TRANSLATION_ROW), Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn distances_ignore_height() {
    // 3-4-5 on the ground, any height.
    assert_eq!(
        ground_distance(Vec3::new(0.0, 9.0, 0.0), Vec3::new(3.0, 0.0, 4.0)),
        5.0
    );
    let line = [ai_point(0.0, 0.0, 0.0), ai_point(10.0, 0.0, 10.0)];
    assert_eq!(nearest(&line, Vec3::new(9.0, 5.0, 0.0)), Some((1, 1.0)));
    assert_eq!(nearest(&[], Vec3::default()), None);
}

#[test]
fn finds_crossings_of_open_and_closed_lines() {
    // A square loop; a gate across the closing edge only counts when the loop is closed.
    let line = [
        ai_point(0.0, 0.0, 0.0),
        ai_point(10.0, 0.0, 10.0),
        ai_point(10.0, 10.0, 20.0),
        ai_point(0.0, 10.0, 30.0),
    ];
    let across_bottom = (Vec3::new(5.0, 0.0, -1.0), Vec3::new(5.0, 0.0, 1.0));
    assert!(crosses_line(across_bottom.0, across_bottom.1, &line, false));
    let across_closing = (Vec3::new(-1.0, 0.0, 5.0), Vec3::new(1.0, 0.0, 5.0));
    assert!(!crosses_line(
        across_closing.0,
        across_closing.1,
        &line,
        false
    ));
    assert!(crosses_line(
        across_closing.0,
        across_closing.1,
        &line,
        true
    ));
    let outside = (Vec3::new(20.0, 0.0, 0.0), Vec3::new(30.0, 0.0, 0.0));
    assert!(!crosses_line(outside.0, outside.1, &line, true));
    assert!(!crosses_line(outside.0, outside.1, &[], true));
}

#[test]
fn segment_crossing_handles_touching_and_parallel() {
    // Touching ends count; parallel offset segments do not.
    let o = Vec3::default();
    let x = Vec3::new(1.0, 0.0, 0.0);
    assert!(segments_cross(o, x, x, Vec3::new(1.0, 0.0, 1.0)));
    assert!(!segments_cross(
        o,
        x,
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 1.0)
    ));
    // Collinear: overlapping counts, apart does not.
    assert!(segments_cross(
        o,
        x,
        Vec3::new(0.5, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0)
    ));
    assert!(!segments_cross(
        o,
        x,
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(3.0, 0.0, 0.0)
    ));
}
