//! Unit tests for the session's element rearranging.

use stb_core::editor::DEFAULT_WIDTH_M;

use crate::session::tests::stadium;

/// The middle of the road at the marker for element `index` at `fraction`, as a map point.
fn centre(s: &crate::session::Session, index: usize, fraction: f64) -> [f64; 2] {
    let (left, right) = s.split_marker(index, fraction).expect("marker");
    [
        f64::from(left[0] + right[0]) / 2.0,
        f64::from(left[1] + right[1]) / 2.0,
    ]
}

#[test]
fn duplicate_move_and_split_edit_the_layout() {
    let mut s = stadium();
    assert_eq!(s.element_count(), 4);
    s.duplicate_element(0).expect("duplicate");
    assert_eq!(s.element_count(), 5);
    assert_eq!(s.editor().selected(), Some(1));
    s.move_element(1, 3).expect("move");
    assert_eq!(s.editor().selected(), Some(3));
    s.split_element(0, 0.5).expect("split");
    assert_eq!(s.element_count(), 6);
}

#[test]
fn refusals_read_as_text() {
    let mut s = stadium();
    // Element 1 is a corner; element 99 does not exist.
    assert!(s.split_element(1, 0.5).is_err());
    assert!(s.duplicate_element(99).is_err());
    assert!(s.move_element(0, 99).is_err());
    assert_eq!(s.element_count(), 4);
}

#[test]
fn a_map_point_on_the_straight_reads_as_its_share() {
    let s = stadium();
    for fraction in [0.1, 0.25, 0.5, 0.9] {
        let at = s
            .split_fraction_at(0, centre(&s, 0, fraction))
            .expect("element");
        assert!((at - fraction).abs() < 1e-3, "{at} vs {fraction}");
    }
    // Past either end holds to the end, and a missing element has no share.
    assert_eq!(s.split_fraction_at(0, centre(&s, 1, 0.5)), Some(1.0));
    assert_eq!(s.split_fraction_at(9, [0.0, 0.0]), None);
}

#[test]
fn the_marker_spans_the_road_and_holds_to_the_straight() {
    let s = stadium();
    let (left, right) = s.split_marker(0, 0.5).expect("marker");
    // The two ends are a road width apart.
    let width = f64::from((left[0] - right[0]).hypot(left[1] - right[1]));
    assert!((width - DEFAULT_WIDTH_M).abs() < 1e-3, "{width}");
    assert_eq!(s.split_marker(9, 0.5), None);
    assert_eq!(s.split_marker(0, 2.0), s.split_marker(0, 1.0));
}

#[test]
fn halves_of_a_split_may_not_be_shorter_than_a_straight_can_be() {
    let mut s = stadium();
    let min = crate::session::Session::min_split_length_m();
    assert_eq!(min, 1.0);
    // 300 m straight: a split 0.5 m from the end leaves a half under the minimum.
    assert!(s.split_element(0, 0.5 / 300.0).is_err());
    assert!(s.split_element(0, min / 300.0 + 1e-9).is_ok());
}
