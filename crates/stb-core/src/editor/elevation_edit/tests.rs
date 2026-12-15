//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::pit::test_support::{ids, stadium, stadium_spec};

/// The stadium document, with no points.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// The stadium document with one linked point `h1` at e1's middle, 5 m high.
fn with_point() -> (Document, Layout) {
    let (mut doc, layout) = (document(), stadium());
    let id = doc
        .add_elevation_point(Station::new("e1", 0.5), 5.0, &layout)
        .unwrap();
    assert_eq!(id, "h1");
    (doc, layout)
}

/// The text of a refused edit.
fn refusal<T: std::fmt::Debug>(result: Result<T, EditError>) -> String {
    result.unwrap_err().to_string()
}

#[test]
fn adding_makes_linked_points_with_fresh_ids() {
    // New points are linked, level, and numbered past the largest id in use.
    let (mut doc, layout) = with_point();
    let p = &doc.elevation_points()[0];
    assert!(p.linked && p.left_m == 5.0 && p.right_m == 5.0);
    let second = doc
        .add_elevation_point(Station::new("e3", 0.5), 1.0, &layout)
        .unwrap();
    assert_eq!(second, "h2");
    doc.remove_elevation_point("h1").unwrap();
    assert_eq!(doc.next_elevation_id(), "h3");
}

#[test]
fn adding_refuses_bad_places_and_heights() {
    // Off the track, too close to another point, or out of range: nothing changes.
    let (mut doc, layout) = with_point();
    assert!(
        refusal(doc.add_elevation_point(Station::new("e9", 0.5), 0.0, &layout))
            .contains("not on the track")
    );
    assert!(
        refusal(doc.add_elevation_point(Station::new("e1", 1.5), 0.0, &layout))
            .contains("not on the track")
    );
    assert!(
        refusal(doc.add_elevation_point(Station::new("e1", 0.5005), 0.0, &layout))
            .contains("apart")
    );
    assert!(
        refusal(doc.add_elevation_point(Station::new("e2", 0.5), f64::NAN, &layout))
            .contains("between")
    );
    assert!(
        refusal(doc.add_elevation_point(Station::new("e2", 0.5), MAX_ELEVATION_M + 1.0, &layout))
            .contains("between")
    );
    assert_eq!(doc.elevation_points().len(), 1);
}

#[test]
fn gaps_are_measured_the_short_way_round_a_circuit() {
    // The very end of the lap is right next to a point at the start line.
    let (mut doc, layout) = (document(), stadium());
    doc.add_elevation_point(Station::new("e1", 0.0), 0.0, &layout)
        .unwrap();
    let near_end = Station::new("e4", 0.9999);
    assert!(refusal(doc.add_elevation_point(near_end, 0.0, &layout)).contains("apart"));
    // On an open section the two ends are a lap apart.
    let mut open = layout;
    open.closed = false;
    assert!(
        doc.add_elevation_point(Station::new("e4", 0.9999), 0.0, &open)
            .is_ok()
    );
}

#[test]
fn moving_slides_a_point_but_not_onto_another() {
    // A point may move near its own old place, but not onto a neighbour.
    let (mut doc, layout) = with_point();
    doc.move_elevation_point("h1", Station::new("e1", 0.5001), &layout)
        .unwrap();
    doc.add_elevation_point(Station::new("e2", 0.5), 0.0, &layout)
        .unwrap();
    assert!(
        refusal(doc.move_elevation_point("h1", Station::new("e2", 0.5), &layout)).contains("apart")
    );
    assert!(
        refusal(doc.move_elevation_point("h7", Station::new("e2", 0.1), &layout))
            .contains("no elevation point h7")
    );
    doc.move_elevation_point("h1", Station::new("e3", 0.2), &layout)
        .unwrap();
    assert_eq!(doc.elevation_points()[0].at, Station::new("e3", 0.2));
}

#[test]
fn linked_points_move_both_edges_whichever_is_set() {
    // Setting any edge of a linked point lifts the whole station.
    let (mut doc, _) = with_point();
    for (edge, height) in [(Edge::Left, 2.0), (Edge::Right, 3.0), (Edge::Both, 4.0)] {
        doc.set_elevation_height("h1", edge, height).unwrap();
        let p = &doc.elevation_points()[0];
        assert_eq!((p.left_m, p.right_m), (height, height));
    }
    assert!(refusal(doc.set_elevation_height("h1", Edge::Both, f64::INFINITY)).contains("between"));
    assert!(
        refusal(doc.set_elevation_height("h2", Edge::Both, 1.0)).contains("no elevation point")
    );
}

#[test]
fn split_points_set_one_edge_or_shift_both() {
    // Unlinked, each edge moves alone; "both" moves the centre and keeps the banking.
    let (mut doc, _) = with_point();
    doc.set_elevation_linked("h1", false).unwrap();
    doc.set_elevation_height("h1", Edge::Left, 7.0).unwrap();
    doc.set_elevation_height("h1", Edge::Right, 3.0).unwrap();
    doc.set_elevation_height("h1", Edge::Both, 10.0).unwrap();
    let p = &doc.elevation_points()[0];
    assert_eq!((p.left_m, p.right_m), (12.0, 8.0));
    // A shift that pushes one edge past the limit is refused.
    let near_top = MAX_ELEVATION_M - 1.0;
    assert!(
        doc.set_elevation_height("h1", Edge::Both, near_top)
            .is_err()
    );
    // Linking again levels both edges at their mean.
    doc.set_elevation_linked("h1", true).unwrap();
    let p = &doc.elevation_points()[0];
    assert_eq!((p.left_m, p.right_m, p.linked), (10.0, 10.0, true));
    assert!(doc.set_elevation_linked("h9", true).is_err());
}

#[test]
fn removing_an_element_takes_its_points_with_it() {
    // Points on the removed element go; others stay.
    let (mut doc, layout) = with_point();
    doc.add_elevation_point(Station::new("e3", 0.5), 1.0, &layout)
        .unwrap();
    doc.remove(0).unwrap();
    let left: Vec<&str> = doc
        .elevation_points()
        .iter()
        .map(|p| p.id.as_str())
        .collect();
    assert_eq!(left, vec!["h2"]);
    assert!(doc.remove_elevation_point("h1").is_err());
}

#[test]
fn reversing_flips_fractions_and_swaps_edges() {
    // Each point stays at its spot on its element, seen from the other end.
    let (mut doc, _) = with_point();
    doc.elevation[0].at.fraction = 0.25;
    (doc.elevation[0].left_m, doc.elevation[0].right_m) = (6.0, 4.0);
    doc.reverse_elevation();
    let p = &doc.elevation_points()[0];
    assert_eq!((p.at.fraction, p.left_m, p.right_m), (0.75, 4.0, 6.0));
}

#[test]
fn check_height_accepts_the_limits() {
    // The limits themselves are allowed.
    assert!(check_height(MAX_ELEVATION_M).is_ok());
    assert!(check_height(-MAX_ELEVATION_M).is_ok());
    assert!(no_point("h3").to_string().contains("h3"));
}
