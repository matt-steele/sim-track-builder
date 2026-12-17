//! Unit tests for the parent module.
use super::grid::tiles_holding;
use super::*;
use stb_core::math::Vec3;

/// Frames of a level road 200 m east from x = `dx`, 10 m wide, every 10 m (left is -Z).
pub(super) fn frames(dx: f64) -> Vec<Frame> {
    (0..=20)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            Frame::flat(
                Vec3::new(x + dx, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect()
}

/// A session with the straight road set.
pub(super) fn session() -> TerrainSession {
    let mut s = TerrainSession::default();
    s.set_road(&frames(0.0), false).unwrap();
    s
}

#[test]
fn starts_empty() {
    // No ground, tiles or road until a road is set.
    let s = TerrainSession::default();
    assert_eq!(s.tile_counts(), (0, 0));
    assert!(s.tile_arrays(0).is_err());
    assert!(s.road().is_empty());
    assert_eq!(s.road_arrays(), MeshArrays::default());
}

#[test]
fn set_road_builds_ground_round_the_track() {
    // The road becomes centre samples; the grid covers it with the margin.
    let s = session();
    assert_eq!(s.road().len(), 21);
    assert_eq!(s.road()[3].position, Vec3::new(30.0, 0.0, 0.0));
    assert!((s.road()[3].half_width_m - 5.0).abs() < 1e-9);
    let (cols, rows) = s.tile_counts();
    assert!(cols >= 2 && rows >= 1);
    let tile = s.tile_arrays(0).unwrap();
    assert!(!tile.positions.is_empty() && tile.indices.len().is_multiple_of(3));
    assert!(s.tile_arrays(cols * rows).is_err());
    // The road mesh is drawn from the same frames.
    assert_eq!(
        s.road_arrays(),
        road_arrays(
            &frames(0.0),
            false,
            &s.texture_layout().expect("a layout").lap_run()
        )
    );
}

#[test]
fn set_road_refuses_no_frames_and_closes_loops() {
    // No frames is refused; a closed road repeats its first sample.
    let mut s = TerrainSession::default();
    assert!(s.set_road(&[], false).is_err());
    s.set_road(&frames(0.0), true).unwrap();
    assert_eq!(s.road().len(), 22);
    assert_eq!(s.road()[21], s.road()[0]);
}

#[test]
fn set_road_refuses_a_grid_too_large() {
    // Frames 100 km apart need more nodes than a grid may have.
    let mut s = TerrainSession::default();
    let east = Vec3::new(1.0, 0.0, 0.0);
    let far = [
        Frame::flat(Vec3::new(0.0, 0.0, 0.0), east, 0.0, 5.0, 5.0),
        Frame::flat(Vec3::new(100_000.0, 0.0, 0.0), east, 100_000.0, 5.0, 5.0),
    ];
    assert!(s.set_road(&far, false).is_err());
}

#[test]
fn set_road_lists_only_the_tiles_whose_ground_changed() {
    // A new grid redraws every tile; the same road again redraws none.
    let mut s = TerrainSession::default();
    let (cols, rows) = {
        let all = s.set_road(&frames(0.0), false).unwrap();
        let counts = s.tile_counts();
        assert_eq!(all.len(), counts.0 * counts.1);
        counts
    };
    assert!(s.set_road(&frames(0.0), false).unwrap().is_empty());
    // Raising the far end lifts the ground there but not at the start.
    let mut hill = frames(0.0);
    for f in &mut hill[15..] {
        f.position.y = 6.0;
    }
    let changed = s.set_road(&hill, false).unwrap();
    assert!(!changed.is_empty() && changed.len() < cols * rows);
    assert!(changed.iter().all(|&i| i < cols * rows));
}

#[test]
fn tiles_holding_counts_border_nodes_in_both_tiles() {
    // With 8 cells a tile: node 3 is in tile 0, node 8 closes tile 0 and opens tile 1.
    assert_eq!(tiles_holding(3, 8, 4).collect::<Vec<_>>(), vec![0]);
    assert_eq!(tiles_holding(8, 8, 4).collect::<Vec<_>>(), vec![1, 0]);
    assert_eq!(tiles_holding(0, 8, 4).collect::<Vec<_>>(), vec![0]);
    // The last node clamps to the last tile.
    assert_eq!(tiles_holding(32, 8, 4).collect::<Vec<_>>(), vec![3]);
}

#[test]
fn changed_tiles_is_empty_without_ground() {
    // Before a road is set there are no tiles to list.
    assert!(TerrainSession::default().changed_tiles(None).is_empty());
}

#[test]
fn helpers_compute_bounds_and_coverage() {
    // The box includes half widths; coverage needs half the margin to spare.
    let east = Vec3::new(1.0, 0.0, 0.0);
    let road: Vec<RoadSample> = [Vec3::new(0.0, 0.0, 0.0), Vec3::new(100.0, 0.0, 0.0)]
        .into_iter()
        .map(|p| RoadSample::from_frame(&Frame::flat(p, east, p.x, 5.0, 5.0)))
        .collect();
    let (lo, hi) = bounds(&road);
    assert_eq!((lo, hi), ([-5.0, -5.0], [105.0, 5.0]));
    let spec = GridSpec::around(lo, hi, MARGIN_M, GRID_SPACING_M).unwrap();
    assert!(covers(&spec, lo, hi));
    assert!(!covers(&spec, lo, [hi[0] + MARGIN_M, hi[1]]));
}

#[test]
fn set_road_with_the_same_road_keeps_the_ground() {
    // The fit is skipped, so the ground shown stays exactly as it was.
    let mut s = session();
    let before = s.shown.clone();
    assert!(s.set_road(&frames(0.0), false).unwrap().is_empty());
    assert_eq!(s.shown, before);
    // Closing the same frames into a loop is a different road, so it is taken up.
    s.set_road(&frames(0.0), true).unwrap();
    assert!(s.closed && s.road().len() == frames(0.0).len() + 1);
}

#[test]
fn the_road_stays_level_on_ground_that_rises_beside_it() {
    // Terrain points raise the natural ground beside the road; the shown ground under
    // the road still sits just below it, and a far move of the road starts a new grid.
    let mut s = session();
    let natural = s.natural.as_ref().unwrap().sample(100.0, 0.0);
    let under_road = s.shown.as_ref().unwrap().sample(100.0, 0.0);
    assert!((under_road + PREVIEW_SINK_M).abs() < 1e-4 && natural.abs() < 1e-9);
    let before = *s.shown.as_ref().unwrap().spec();
    s.set_road(&frames(5000.0), false).unwrap();
    assert_ne!(s.shown.as_ref().unwrap().spec(), &before);
}
