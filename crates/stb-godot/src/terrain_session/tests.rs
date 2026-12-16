//! Unit tests for the parent module.
use super::*;

/// Frames of a level road 200 m east from x = `dx`, 10 m wide, every 10 m (left is -Z).
fn frames(dx: f64) -> Vec<Frame> {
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
fn session() -> TerrainSession {
    let mut s = TerrainSession::default();
    s.set_road(&frames(0.0), false).unwrap();
    s
}

/// A ray straight down onto map point (x, y) from 100 m up.
fn down_at(x: f64, y: f64) -> Ray {
    Ray::new(Vec3::new(x, 100.0, y), Vec3::new(0.0, -1.0, 0.0))
}

#[test]
fn starts_empty() {
    // No ground, tiles, road or handle until a road is set.
    let mut s = TerrainSession::default();
    assert_eq!(s.tile_counts(), (0, 0));
    assert!(s.tile_arrays(0).is_err());
    assert!(s.road().is_empty());
    assert_eq!(s.road_arrays(), MeshArrays::default());
    assert_eq!(s.handle_position(), None);
    assert_eq!(s.pick(&down_at(0.0, 0.0), 0.0, 1.0), Pick::Nothing);
    assert!(s.drag_to(&down_at(0.0, 0.0)).is_empty());
    assert!(!s.end_drag());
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
        road_arrays(&frames(0.0), false, &KerbBands::default())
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
fn set_road_with_the_same_road_keeps_the_ground_and_ends_a_drag() {
    // The fit is skipped, so sculpted ground beside the road stays exactly as shown.
    let mut s = session();
    assert!(s.place(&down_at(100.0, 60.0)));
    let knob = s.handle_position().unwrap() + UP * 2.0;
    let side = Ray::new(knob + Vec3::new(0.0, 0.0, 30.0), Vec3::new(0.0, 0.0, -1.0));
    assert!(s.grab(&side, 2.0, 1.0));
    let lifted = Ray::new(knob + Vec3::new(0.0, 5.0, 30.0), Vec3::new(0.0, 0.0, -1.0));
    assert!(!s.drag_to(&lifted).is_empty());
    let before = s.shown.clone();
    assert!(s.set_road(&frames(0.0), false).unwrap().is_empty());
    assert_eq!(s.shown, before);
    assert!(
        !s.end_drag(),
        "the drag should have ended with the road set"
    );
    // Closing the same frames into a loop is a different road, so it is taken up.
    s.set_road(&frames(0.0), true).unwrap();
    assert!(s.closed && s.road().len() == frames(0.0).len() + 1);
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
fn click_moves_the_handle_then_drag_raises_the_ground() {
    // Click the ground 60 m beside the road: the handle moves there, on the ground.
    let mut s = session();
    assert_eq!(s.pick(&down_at(100.0, 60.0), 0.0, 2.0), Pick::Moved);
    let at = s.handle_position().unwrap();
    assert!((at.x - 100.0).abs() <= GRID_SPACING_M && (at.z - 60.0).abs() <= GRID_SPACING_M);
    assert!(at.y.abs() < 1e-6);
    // Grab it from the side, then point 5 m higher: the ground follows.
    let eye = Vec3::new(at.x, at.y, at.z + 50.0);
    assert_eq!(s.pick(&Ray::new(eye, at - eye), 0.0, 2.0), Pick::Grabbed);
    let target = at + Vec3::new(0.0, 5.0, 0.0);
    let changed = s.drag_to(&Ray::new(eye, target - eye));
    assert!(!changed.is_empty());
    let (cols, rows) = s.tile_counts();
    assert!(changed.iter().all(|i| *i < cols * rows));
    assert!((s.handle_position().unwrap().y - 5.0).abs() < 1e-3);
    assert!(s.end_drag());
    assert!(s.drag_to(&Ray::new(eye, target - eye)).is_empty());
}

#[test]
fn the_road_stays_level_when_ground_is_raised_beside_it() {
    // Raise ground near the road: the shown ground under the road stays just below it.
    let mut s = session();
    s.pick(&down_at(100.0, 24.0), 0.0, 2.0);
    let at = s.handle_position().unwrap();
    let eye = Vec3::new(at.x + 50.0, at.y, at.z);
    s.pick(&Ray::new(eye, at - eye), 0.0, 2.0);
    s.drag_to(&Ray::new(eye, at + Vec3::new(0.0, 10.0, 0.0) - eye));
    let under_road = s.shown.as_ref().unwrap().sample(100.0, 0.0);
    assert!((under_road + PREVIEW_SINK_M).abs() < 1e-4);
    // The natural ground under the road did rise; the road just covers it.
    assert!(s.natural.as_ref().unwrap().sample(100.0, 0.0) > 0.0);
}

#[test]
fn moving_the_road_keeps_sculpting_when_it_still_fits() {
    // Sculpt, then shift the road 10 m: the hill survives; a far move starts afresh.
    let mut s = session();
    s.pick(&down_at(100.0, 80.0), 0.0, 2.0);
    let at = s.handle_position().unwrap();
    let eye = Vec3::new(at.x, at.y, at.z + 50.0);
    s.pick(&Ray::new(eye, at - eye), 0.0, 2.0);
    s.drag_to(&Ray::new(eye, at + Vec3::new(0.0, 3.0, 0.0) - eye));
    s.set_road(&frames(10.0), false).unwrap();
    assert!(s.handle_position().unwrap().y > 2.0);
    s.set_road(&frames(5000.0), false).unwrap();
    assert_eq!(s.handle_position(), None);
}

#[test]
fn a_miss_and_a_parallel_grab_do_nothing() {
    // A ray into the sky misses; a ray straight down the handle's axis cannot drag it.
    let mut s = session();
    let sky = Ray::new(Vec3::new(0.0, 10.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    assert_eq!(s.pick(&sky, 0.0, 2.0), Pick::Nothing);
    s.pick(&down_at(100.0, 60.0), 0.0, 2.0);
    let at = s.handle_position().unwrap();
    // Straight down onto the handle: inside the grab sphere but along the axis, so it re-picks the ground.
    assert_eq!(s.pick(&down_at(at.x, at.z), 0.0, 2.0), Pick::Moved);
    assert!(!s.end_drag());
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
fn the_knob_above_the_ground_is_what_grabs() {
    // With the knob 10 m up, a ray at the ground point misses it and re-picks the ground.
    let mut s = session();
    s.pick(&down_at(100.0, 60.0), 0.0, 2.0);
    let at = s.handle_position().unwrap();
    let eye = Vec3::new(at.x, at.y + 10.0, at.z + 50.0);
    let at_ground = Ray::new(eye, at - eye);
    let at_knob = Ray::new(eye, at + Vec3::new(0.0, 10.0, 0.0) - eye);
    assert_eq!(s.pick(&at_ground, 10.0, 1.0), Pick::Moved);
    assert_eq!(s.pick(&at_knob, 10.0, 1.0), Pick::Grabbed);
}

#[test]
fn grab_and_place_are_separate_steps() {
    // grab never moves the handle; place never starts a drag.
    let mut s = session();
    assert!(
        !s.grab(&down_at(100.0, 60.0), 0.0, 2.0),
        "nothing to grab yet"
    );
    assert!(s.place(&down_at(100.0, 60.0)));
    let at = s.handle_position().unwrap();
    assert!(!s.end_drag(), "place started a drag");
    let eye = Vec3::new(at.x, at.y, at.z + 50.0);
    let elsewhere = Ray::new(eye, Vec3::new(at.x + 30.0, 0.0, at.z) - eye);
    assert!(!s.grab(&elsewhere, 0.0, 2.0));
    assert_eq!(s.handle_position(), Some(at), "grab moved the handle");
    assert!(s.grab(&Ray::new(eye, at - eye), 0.0, 2.0));
    assert!(s.end_drag());
    let sky = Ray::new(Vec3::new(0.0, 10.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    assert!(!s.place(&sky));
}

#[test]
fn kerbs_set_on_a_circuit_are_drawn_and_cut_the_road() {
    // A straight closed "lap" of the test road with one left kerb from 50 m to 150 m.
    use stb_core::kerb::{KerbProfile, KerbSpan};
    use stb_core::pit::Side;
    let mut s = TerrainSession::default();
    s.set_road(&frames(0.0), true).unwrap();
    assert!(s.kerb_arrays().is_empty());
    let full = s.road_arrays();
    s.set_kerbs(KerbBands {
        spans: vec![KerbSpan {
            side: Side::Left,
            start_s: 50.0,
            length_m: 100.0,
            width_m: 1.0,
            height_m: 0.05,
            profile: KerbProfile::Flat,
        }],
        lap_m: 210.0,
        closed: true,
    });
    assert_eq!(s.kerb_arrays().len(), 1);
    assert_ne!(s.road_arrays(), full);
    // Clearing the kerbs restores the full road.
    s.set_kerbs(KerbBands::default());
    assert!(s.kerb_arrays().is_empty());
    assert_eq!(s.road_arrays(), full);
}

#[test]
fn default_kerbs_on_an_open_section_are_drawn() {
    // An open stadium ends on a frame at its full length; its kerbs still draw.
    let mut session = crate::session::tests::stadium();
    session.set_closed(false).unwrap();
    session.place_default_kerbs().unwrap();
    let (frames, closed) = session.road_3d().unwrap();
    let mut terrain = TerrainSession::default();
    terrain.set_road(&frames, closed).unwrap();
    terrain.set_kerbs(session.editor().kerb_bands().unwrap());
    assert_eq!(terrain.kerb_arrays().len(), session.kerb_views().len());
}
