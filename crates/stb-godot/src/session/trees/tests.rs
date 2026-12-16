//! Unit tests for the parent module.
use super::*;
use crate::session::tests::stadium;
use crate::session::wall_edit::tests::road_point;

/// The stadium with one band on the right of the first straight, 15 to 45 m out.
fn with_band() -> (Session, String) {
    let mut s = stadium();
    let (from, to) = (road_point(&s, 40.0, -1.0), road_point(&s, 120.0, -1.0));
    let id = s.add_tree_band_between(from, to, false).unwrap();
    (s, id)
}

#[test]
fn names_labels_and_ranges_come_from_the_core() {
    assert_eq!(Session::tree_species_names().len(), TreeSpecies::ALL.len());
    assert_eq!(
        Session::tree_species_labels()[0],
        TreeSpecies::ALL[0].label()
    );
    assert_eq!(Session::tree_rule_names().len(), TreeRule::ALL.len());
    assert_eq!(
        Session::tree_rule_range("depthM"),
        Some(TreeRule::Depth.range())
    );
    assert_eq!(Session::tree_rule_range("colour"), None);
}

#[test]
fn a_band_view_has_its_values_outline_and_ends() {
    let (s, id) = with_band();
    let view = &s.tree_bands()[0];
    assert_eq!(
        (view.id.as_str(), view.number, view.side),
        (id.as_str(), 1, "right")
    );
    assert_eq!(view.rules.len(), TreeRule::ALL.len());
    assert_eq!(view.weights.len(), TreeSpecies::ALL.len());
    assert!(view.error.is_empty());
    // Near edge then far edge back, the same number of points each.
    assert!(view.outline.len() >= 4 && view.outline.len() % 2 == 0);
    let (start, end) = view.ends().unwrap();
    let apart = (f64::from(end[0] - start[0])).hypot(f64::from(end[1] - start[1]));
    assert!(
        (apart - view.length_m).abs() < 2.0,
        "{apart} {}",
        view.length_m
    );
}

#[test]
fn a_band_that_does_not_fit_says_why_and_has_no_ends() {
    let view = TreeBandView {
        id: "t1".into(),
        number: 1,
        side: "left",
        rules: Vec::new(),
        weights: Vec::new(),
        seed: 1,
        length_m: 0.0,
        outline: Vec::new(),
        error: "gone".into(),
    };
    assert_eq!(view.ends(), None);
}

#[test]
fn bands_and_handles_are_picked_on_the_map() {
    let (s, id) = with_band();
    let half = s.editor().layout().track_at(10.0).half_width;
    // Inside the band, 30 m out on the right; not on the road or past its end.
    let inside_band = road_point(&s, 80.0, -(half + 30.0));
    assert_eq!(s.tree_band_at(inside_band), Some(id.clone()));
    assert_eq!(s.tree_band_at(road_point(&s, 80.0, 0.0)), None);
    assert_eq!(s.tree_band_at(road_point(&s, 160.0, -(half + 30.0))), None);
    // The handles sit mid-depth at each end.
    let start = road_point(&s, 40.0, -(half + 30.0));
    assert_eq!(s.tree_handle_at(start, 3.0), Some(format!("{id}/start")));
    let end = road_point(&s, 120.0, -(half + 30.0));
    assert_eq!(s.tree_handle_at(end, 3.0), Some(format!("{id}/end")));
    assert_eq!(s.tree_handle_at(inside_band, 3.0), None);
    // With both ends in reach, the nearer wins whichever comes first.
    let near_end = road_point(&s, 110.0, -(half + 30.0));
    assert_eq!(s.tree_handle_at(near_end, 500.0), Some(format!("{id}/end")));
    let near_start = road_point(&s, 50.0, -(half + 30.0));
    assert_eq!(
        s.tree_handle_at(near_start, 500.0),
        Some(format!("{id}/start"))
    );
}

#[test]
fn trees_are_scattered_once_per_document() {
    // Asking twice scatters once; an edit scatters again.
    let (mut s, id) = with_band();
    let (points, species) = s.tree_points();
    assert!(!points.is_empty());
    assert_eq!(points.len(), species.len());
    assert!(
        species
            .iter()
            .all(|i| usize::from(*i) < TreeSpecies::ALL.len())
    );
    let _ = s.band_trees();
    assert_eq!(s.band_trees.made(), 1);
    s.set_tree_seed(&id, 7).unwrap();
    assert_ne!(s.tree_points().0, points);
    assert_eq!(s.band_trees.made(), 2);
}

#[test]
fn inside_follows_the_even_odd_rule() {
    let square = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    assert!(inside(&square, [5.0, 5.0]));
    assert!(!inside(&square, [15.0, 5.0]));
    assert!(!inside(&[], [0.0, 0.0]));
}
