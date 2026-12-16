//! Unit tests for the parent module.
use super::*;
use crate::math::Vec3;

/// A level frame at world (`x`, 0, `z`) heading east, `half` metres each side.
fn frame(x: f64, z: f64, half: f64) -> Frame {
    Frame::flat(
        Vec3::new(x, 0.0, z),
        Vec3::new(1.0, 0.0, 0.0),
        x,
        half,
        half,
    )
}

#[test]
fn detail_normal_repeats_are_the_image_over_the_tile() {
    // A constant per surface, so the preview's materials can stay the same.
    assert_eq!(road_normal_mult(), ROAD_ATLAS_M / ROAD_NORMAL_TILE_M);
    assert_eq!(road_normal_mult(), 256.0);
    assert_eq!(grass_normal_mult(), LAND_FRAME_M / GRASS_NORMAL_TILE_M);
    assert_eq!(grass_normal_mult(), 1024.0);
}

#[test]
fn the_land_plan_is_centred_on_the_road() {
    // A road from x 0 to 200 along z 50 puts the square's centre at (100, 50).
    let lap = [frame(0.0, 50.0, 5.0), frame(200.0, 50.0, 5.0)];
    let plan = land_plan(&lap);
    assert_eq!(plan.size_m, LAND_FRAME_M);
    assert_eq!(plan.min_x, 100.0 - LAND_FRAME_M / 2.0);
    assert_eq!(plan.min_z, 50.0 - LAND_FRAME_M / 2.0);
}

#[test]
fn a_texture_layout_puts_the_pit_lane_after_the_lap() {
    // The widest frame (the pit's 30 m here) sets the column; the lane starts on
    // the piece after the lap's last.
    let lap = [frame(0.0, 0.0, 5.0), frame(1500.0, 0.0, 5.0)];
    let pit = [frame(0.0, 20.0, 15.0)];
    let layout = TextureLayout::new(&lap, 1500.0, &pit).unwrap();
    assert_eq!(layout.atlas.column_m, 40.0);
    assert_eq!(layout.pit_offset_m, 2.0 * layout.atlas.piece_m);
    assert_eq!(layout.plan, land_plan(&lap));
    assert_eq!(layout.pit_m, 0.0, "one frame, no length");
    assert_eq!(layout.lap_run().offset_m, 0.0);
    assert_eq!(layout.pit_run().offset_m, layout.pit_offset_m);
    assert_eq!(layout.pit_run().atlas, &layout.atlas);
}

#[test]
fn a_road_wider_than_the_atlas_has_no_layout() {
    // No column fits in the square.
    let lap = [frame(0.0, 0.0, ROAD_ATLAS_M)];
    assert!(TextureLayout::new(&lap, 100.0, &[]).is_none());
}

#[test]
fn the_pit_length_is_its_last_frames_distance() {
    let lap = [frame(0.0, 0.0, 5.0), frame(1500.0, 0.0, 5.0)];
    let mut end = frame(120.0, 20.0, 5.0);
    end.distance = 120.0;
    let layout = TextureLayout::new(&lap, 1500.0, &[frame(0.0, 20.0, 5.0), end]).unwrap();
    assert_eq!(layout.pit_m, 120.0);
    assert_eq!(TextureLayout::new(&lap, 1500.0, &[]).unwrap().pit_m, 0.0);
}
