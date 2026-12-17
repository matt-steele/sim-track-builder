//! Unit tests for the parent module.
use crate::session::runoff::tests::with_area;
use crate::session::tests::stadium;

#[test]
fn a_track_with_neither_has_no_other_roads() {
    assert!(stadium().preview_other_roads().is_empty());
}

#[test]
fn a_pit_lane_is_a_road_the_ground_meets() {
    // The lane's frames, as road samples with the lane's width.
    let mut s = stadium();
    s.add_pit_lane(0).expect("pit lane");
    let chains = s.preview_other_roads();
    assert!(!chains.is_empty() && chains[0].len() > 10);
    // The lane opens from the track edge, so only its body has the full width.
    assert!(chains[0].iter().any(|r| r.half_width_m > 1.0));
}

#[test]
fn an_areas_outer_edge_is_a_zero_width_seam() {
    // Only the area's own outer edges are seams: its edge along the road is the road's.
    let chains = with_area().preview_other_roads();
    assert!(!chains.is_empty());
    assert!(chains.iter().flatten().all(|v| v.half_width_m == 0.0));
}
