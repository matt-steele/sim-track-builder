//! Unit tests for the parent module.
use super::super::frame::frames;
use super::*;
use crate::math::Vec3;
use crate::wall::WallSection;

#[test]
fn red_blocks_stand_one_a_metre_with_gaps_between() {
    let sections: Vec<WallSection> = (0..=4)
        .map(|i| WallSection {
            near: Vec3::new(f64::from(i), 0.0, 0.0),
            far: Vec3::new(f64::from(i), 0.0, 0.3),
            along_m: f64::from(i),
        })
        .collect();
    let pieces = pieces(&frames(&sections, 1.0, &|_| 0.0));
    // Blocks start at 0, 1, 2 and 3 m.
    assert_eq!(pieces.len(), 4);
    assert_eq!(pieces[0].vertices.len(), 20);
}

#[test]
fn red_uv_is_plain_red_everywhere() {
    assert_eq!(red_uv(3.0, (1.0, 2.0)), red_uv(0.0, (0.0, 0.0)));
}

#[test]
fn the_crash_layer_is_one_slab_a_section_pair() {
    let sections: Vec<WallSection> = (0..=3)
        .map(|i| WallSection {
            near: Vec3::new(f64::from(i), 0.0, 0.0),
            far: Vec3::new(f64::from(i), 0.0, 0.6),
            along_m: f64::from(i),
        })
        .collect();
    let pieces = slab(&frames(&sections, 1.0, &|_| 0.0));
    assert_eq!(pieces.len(), 3);
    assert_eq!(pieces[0].vertices.len(), 20);
}

#[test]
fn crash_uv_runs_along_the_wall_in_the_side_band() {
    assert!((crash_uv(CRASH_TILE_M, (0.0, 0.0)).0 - 1.0).abs() < 1e-9);
    assert!((crash_uv(0.0, (5.0, 5.0)).1 - SIDE_V).abs() < 1e-9);
}
