//! Unit tests for the parent module.
use super::*;
use stb_core::kerb::KerbBands;
use stb_core::math::Vec3;
use stb_core::track::Frame;

/// Frames of a level road 200 m east, 10 m wide, every 10 m (left is -Z).
fn frames() -> Vec<Frame> {
    (0..=20)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            Frame::flat(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect()
}

#[test]
fn the_road_is_laid_out_in_the_atlas_or_tiled_without_one() {
    // With a road, the strip uses the lap's run; before one, it is empty.
    let mut s = TerrainSession::default();
    assert_eq!(s.road_arrays(), MeshArrays::default());
    s.set_road(&frames(), false).unwrap();
    let layout = s.texture_layout().unwrap();
    let expected = road_arrays(&frames(), false, &layout.lap_run());
    assert_eq!(s.road_arrays(), expected);
    assert!(FALLBACK_UV.is_valid());
}

#[test]
fn kerbs_set_on_a_circuit_are_drawn_beside_the_full_road() {
    // A straight closed "lap" of the test road with one left kerb from 50 m to 150 m.
    use stb_core::kerb::{KerbProfile, KerbSpan};
    use stb_core::pit::Side;
    let mut s = TerrainSession::default();
    s.set_road(&frames(), true).unwrap();
    assert!(s.kerb_arrays().is_empty());
    let full = s.road_arrays();
    s.set_kerbs(KerbBands {
        spans: vec![KerbSpan {
            side: Side::Left,
            start_s: 50.0,
            length_m: 100.0,
            width_m: 1.0,
            height_m: 0.05,
            shape: KerbProfile::Flat.shape(),
        }],
        lap_m: 210.0,
        closed: true,
    });
    assert_eq!(s.kerb_arrays().len(), 1);
    // The road keeps its full width: kerbs lie outside it.
    assert_eq!(s.road_arrays(), full);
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

#[test]
fn the_texture_layout_follows_the_road_and_pit_lane() {
    // None before a road; with one, the grass square centres on it and the pit
    // lane (none here) would start after the lap.
    assert!(TerrainSession::default().texture_layout().is_none());
    let mut s = TerrainSession::default();
    s.set_road(&frames(), false).unwrap();
    let layout = s.texture_layout().unwrap();
    assert_eq!(layout.plan, stb_core::scene::land_plan(&frames()));
    assert_eq!(layout.pit_offset_m, layout.atlas.next_offset(200.0));
}

#[test]
fn a_wide_pit_lane_widens_the_atlas_columns() {
    // A 40 m wide lane beside the 10 m road sets the column width (40 + 2 gutters,
    // rounded up to pairs of 4 m tiles).
    let lane: Vec<Frame> = (0..3)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            Frame::flat(
                Vec3::new(x, 0.0, 30.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                20.0,
                20.0,
            )
        })
        .collect();
    let mut s = TerrainSession::default();
    s.set_road(&frames(), false).unwrap();
    s.set_pit(Some(stb_core::scene::PitScene {
        lane: stb_core::track::Centreline::new(lane, 25.0).unwrap(),
        boxes: Vec::new(),
        paint: stb_core::pit::PitPaint::default(),
        decks: Vec::new(),
        structure: Vec::new(),
        limiter: None,
    }));
    assert_eq!(s.texture_layout().unwrap().atlas.column_m, 48.0);
}

#[test]
fn lap_frames_restart_at_the_export_lap_start() {
    // Starting at 45 m: the frame at 50 m leads, 5 m in, and the one at 40 m is last.
    let lap = LapSpan {
        start_m: 45.0,
        length_m: 210.0,
    };
    let moved = lap_frames(&frames(), lap);
    assert_eq!(moved.len(), frames().len());
    assert_eq!(moved[0].position, frames()[5].position);
    assert!((moved[0].distance - 5.0).abs() < 1e-9);
    assert_eq!(moved.last().unwrap().position, frames()[4].position);
    assert!((moved.last().unwrap().distance - 205.0).abs() < 1e-9);
}

#[test]
fn a_circuit_with_a_lap_draws_its_road_from_the_lap_start() {
    // A closed road with the lap set is laid out from that start, with the lap's
    // length; an open one, or one with no lap, keeps its own start.
    let lap = LapSpan {
        start_m: 45.0,
        length_m: 210.0,
    };
    let mut s = TerrainSession::default();
    s.set_road(&frames(), true).unwrap();
    let unmoved = s.road_arrays();
    s.set_lap(Some(lap));
    let layout = s.texture_layout().unwrap();
    assert_eq!(layout.pit_offset_m, layout.atlas.next_offset(210.0));
    let expected = road_arrays(&lap_frames(&frames(), lap), true, &layout.lap_run());
    assert_eq!(s.road_arrays(), expected);
    assert_ne!(s.road_arrays(), unmoved);
    s.set_road(&frames(), false).unwrap();
    let open = road_arrays(&frames(), false, &s.texture_layout().unwrap().lap_run());
    assert_eq!(s.road_arrays(), open);
    s.set_lap(None);
    s.set_road(&frames(), true).unwrap();
    assert_eq!(s.road_arrays(), unmoved);
}

#[test]
fn the_kerb_texture_follows_the_kerbs_colour_patterns() {
    use stb_core::kerb::{KerbColours, KerbProfile, KerbSpan};
    use stb_core::pit::Side;
    let mut s = TerrainSession::default();
    assert!(s.kerb_texture(16).is_none());
    let span = |colours: Option<&KerbColours>| KerbSpan {
        side: Side::Left,
        start_s: 50.0,
        length_m: 100.0,
        width_m: 1.0,
        height_m: 0.05,
        shape: KerbProfile::Flat.shape().with_colours(colours),
    };
    let bands = |spans| KerbBands {
        spans,
        lap_m: 210.0,
        closed: true,
    };
    s.set_kerbs(bands(vec![span(None)]));
    let plain = s.kerb_texture(16).expect("a texture");
    assert_eq!(plain.width(), 16);
    assert_eq!(s.kerb_texture(-5).expect("a texture").width(), 1);
    let own = KerbColours {
        colours: vec![[0, 0, 250], [250, 250, 0]],
        band_m: 0.5,
    };
    s.set_kerbs(bands(vec![span(Some(&own))]));
    assert_ne!(s.kerb_texture(16), Some(plain));
}
