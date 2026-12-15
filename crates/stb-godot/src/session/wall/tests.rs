//! Unit tests for the parent module.
use super::*;
use crate::session::tests::stadium;
use crate::session::wall_edit::tests::road_point;

/// The stadium with one concrete wall 8 m left of the first straight's edge, from 50 to 150 m.
fn with_wall() -> (Session, String) {
    let mut s = stadium();
    let (from, to) = (road_point(&s, 50.0, 12.0), road_point(&s, 150.0, 12.0));
    let id = s.add_wall_between("concrete", from, to, true).unwrap();
    (s, id)
}

#[test]
fn kinds_and_sides_have_names() {
    assert_eq!(
        Session::wall_kind_names(),
        ["concrete", "tyreWall", "armco", "catchFence"]
    );
    assert_eq!(Session::wall_kind_labels()[3], "Catch fence");
    assert_eq!(side_named("right"), Ok(Side::Right));
    assert_eq!(side_name(Side::Left), "left");
    assert!(side_named("up").is_err());
    assert!(kind_named("hedge").is_err());
}

#[test]
fn walls_are_traced_along_their_face() {
    let (s, id) = with_wall();
    let views = s.walls();
    assert_eq!(views.len(), 1);
    let w = &views[0];
    assert_eq!(
        (w.id.as_str(), w.number, w.kind, w.side),
        (id.as_str(), 1, "concrete", "left")
    );
    assert_eq!(w.label, "Concrete wall");
    assert!(w.error.is_empty());
    // The face runs east, 12 m north of the centreline, about 100 m long.
    let first = w.points[0];
    let expected = road_point(&s, 50.0, 12.0);
    assert!(
        (f64::from(first[0]) - expected[0]).abs() < 0.01,
        "{first:?}"
    );
    assert!(
        (f64::from(first[1]) - expected[1]).abs() < 0.01,
        "{first:?}"
    );
    assert!((w.length_m - 100.0).abs() < 0.5, "{}", w.length_m);
    assert!(w.thickness_m > 0.0 && w.height_m > 0.0 && w.offset_m > 0.0);
}

#[test]
fn walls_and_their_ends_are_picked_near_the_pointer() {
    let (s, id) = with_wall();
    let face = s.walls()[0].points[10];
    let at = [f64::from(face[0]), f64::from(face[1])];
    assert_eq!(s.wall_at(at, 1.0), Some(id.clone()));
    assert_eq!(s.wall_at([0.0, 500.0], 1.0), None);
    let first = s.walls()[0].points[0];
    let at = [f64::from(first[0]), f64::from(first[1]) + 0.5];
    assert_eq!(s.wall_handle_at(at, 1.0), Some(format!("{id}/start")));
    let last = *s.walls()[0].points.last().unwrap();
    let at = [f64::from(last[0]), f64::from(last[1])];
    assert_eq!(s.wall_handle_at(at, 1.0), Some(format!("{id}/end")));
    assert_eq!(s.wall_handle_at([0.0, 500.0], 1.0), None);
}

#[test]
fn a_wall_that_no_longer_fits_says_why() {
    let (mut s, _) = with_wall();
    // A gap far wider than the road is long cannot fit a wall on the inside of the
    // hairpins; force one in, as a layout edit could.
    let mut doc = s.editor().document().clone();
    let mut walls = doc.walls().to_vec();
    let hairpin = doc.ids()[1].clone();
    walls[0].start = stb_core::layout::Station::new(&hairpin, 0.1);
    walls[0].end = stb_core::layout::Station::new(&hairpin, 0.9);
    walls[0].offset_m = stb_core::wall::MAX_OFFSET_M;
    doc.set_walls(walls).unwrap();
    s.editor.open(doc, 0).unwrap();
    let w = &s.walls()[0];
    assert!(w.points.is_empty() && !w.error.is_empty(), "{w:?}");
    assert_eq!(w.length_m, 0.0);
}

#[test]
fn segment_distance_holds_to_the_ends() {
    assert_eq!(segment_distance([5.0, 3.0], [0.0, 0.0], [10.0, 0.0]), 3.0);
    assert_eq!(segment_distance([13.0, 4.0], [0.0, 0.0], [10.0, 0.0]), 5.0);
    assert_eq!(segment_distance([3.0, 4.0], [0.0, 0.0], [0.0, 0.0]), 5.0);
    assert_eq!(
        polyline_length(&[[0.0, 0.0], [3.0, 4.0], [3.0, 10.0]]),
        11.0
    );
}

#[test]
fn the_nearest_of_several_walls_and_ends_wins() {
    let (mut s, first) = with_wall();
    // A second wall carrying on from 152 m: both are near the 151 m mark.
    let (from, to) = (road_point(&s, 152.0, 12.0), road_point(&s, 250.0, 12.0));
    let second = s.add_wall_between("armco", from, to, true).unwrap();
    let near_first = road_point(&s, 150.5, 12.0);
    assert_eq!(s.wall_at(near_first, 5.0), Some(first.clone()));
    assert_eq!(
        s.wall_handle_at(near_first, 5.0),
        Some(format!("{first}/end"))
    );
    let near_second = road_point(&s, 151.8, 12.0);
    assert_eq!(s.wall_at(near_second, 5.0), Some(second.clone()));
    assert_eq!(
        s.wall_handle_at(near_second, 5.0),
        Some(format!("{second}/start"))
    );
}
