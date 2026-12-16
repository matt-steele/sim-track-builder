//! Unit tests for the parent module.
use super::*;

#[test]
fn segment_distance_measures_to_the_nearest_point() {
    assert_eq!(segment_distance((5.0, 3.0), (0.0, 0.0), (10.0, 0.0)), 3.0);
    // Past an end, the distance is to that end.
    assert_eq!(segment_distance((13.0, 4.0), (0.0, 0.0), (10.0, 0.0)), 5.0);
    // A segment of no length is a point.
    assert_eq!(segment_distance((3.0, 4.0), (0.0, 0.0), (0.0, 0.0)), 5.0);
}

#[test]
fn cells_split_the_plan_evenly() {
    assert_eq!(cell_of((0.0, 0.0)), (0, 0));
    assert_eq!(cell_of((CELL_M + 0.1, -0.1)), (1, -1));
}

#[test]
fn a_segment_blocks_within_its_radius_only() {
    let mut k = Keepout::new(1_000.0, true);
    k.add_segment((0.0, 0.0), (100.0, 0.0), 3.0);
    assert!(k.blocks((50.0, 2.9), 0.0, 0.0));
    assert!(!k.blocks((50.0, 3.1), 0.0, 0.0));
    // Far from everything is clear, even with a wide extra for other road.
    assert!(!k.blocks((500.0, 500.0), 0.0, 50.0));
    // A plain segment is never widened.
    assert!(!k.blocks((50.0, 3.1), 0.0, 20.0));
}

#[test]
fn own_road_keeps_its_radius_and_other_road_is_widened() {
    let mut k = Keepout::new(1_000.0, true);
    // Road at lap distance 100 m, 8 m radius.
    k.add_road((0.0, 0.0), (2.0, 0.0), 100.0, 8.0);
    // A tree placed by a band at 101 m, 9 m off: its own road, clear.
    assert!(!k.blocks((1.0, 9.0), 101.0, 10.0));
    // The same spot placed at 600 m along the lap: other road, kept 10 m further.
    assert!(k.blocks((1.0, 9.0), 600.0, 10.0));
    assert!(!k.blocks((1.0, 19.0), 600.0, 10.0));
    // Inside the radius is blocked whoever placed it.
    assert!(k.blocks((1.0, 7.0), 101.0, 0.0));
}

#[test]
fn lap_gaps_wrap_only_on_circuits() {
    let closed = Keepout::new(1_000.0, true);
    assert_eq!(closed.lap_gap(990.0, 10.0), 20.0);
    assert_eq!(closed.lap_gap(10.0, 990.0), 20.0);
    let open = Keepout::new(1_000.0, false);
    assert_eq!(open.lap_gap(990.0, 10.0), 980.0);
}

#[test]
fn a_ring_blocks_inside_and_near_its_edge() {
    let mut k = Keepout::new(1_000.0, true);
    k.add_ring(vec![(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)]);
    assert!(k.blocks((20.0, 20.0), 0.0, 0.0));
    assert!(k.blocks((41.0, 20.0), 0.0, 0.0));
    assert!(!k.blocks((43.0, 20.0), 0.0, 0.0));
    assert!(!k.blocks((-10.0, -10.0), 0.0, 0.0));
}

#[test]
fn a_long_capsule_is_found_from_every_cell_it_crosses() {
    let mut k = Keepout::new(1_000.0, true);
    k.add_segment((-200.0, 0.0), (200.0, 0.0), 1.0);
    for x in [-190.0, -50.0, 0.0, 77.0, 190.0] {
        assert!(k.blocks((x, 0.5), 0.0, 0.0), "{x}");
    }
}
