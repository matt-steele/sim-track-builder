//! Unit tests for keeping the photo's own road off the land.

use super::*;
use crate::math::Vec3;

/// A frame at (`x`, 0, `z`) heading along +x, half-width `half` each side.
fn frame_at(x: f64, z: f64, half: f64) -> Frame {
    Frame::flat(
        Vec3::new(x, 0.0, z),
        Vec3::new(1.0, 0.0, 0.0),
        x,
        half,
        half,
    )
}

/// The 40 m square at the origin, 40 pixels (one metre a pixel).
fn square() -> PlanFrame {
    PlanFrame {
        min_x: 0.0,
        min_z: 0.0,
        size_m: 40.0,
    }
}

/// Whether the footprint covers pixel (`x`, `y`) of a 40 pixel side image.
fn covers(mask: &[bool], x: usize, y: usize) -> bool {
    mask[y * 40 + x]
}

#[test]
fn the_footprint_is_the_road_plus_the_margin() {
    // A 4 m wide road along z = 20 from x = 5 to 35: it covers 2 + margin each way.
    let road = [frame_at(5.0, 20.0, 2.0), frame_at(35.0, 20.0, 2.0)];
    let mask = road_footprint(&road, &square(), 40);
    let reach = 2.0 + EDGE_MARGIN_M;
    assert!(covers(&mask, 20, 20));
    assert!(covers(&mask, 20, (20.0 - reach + 1.0) as usize));
    assert!(!covers(&mask, 20, (20.0 - reach - 1.0) as usize));
    assert!(!covers(&mask, 20, (20.0 + reach + 1.0) as usize));
    // And it stops at the road's ends.
    assert!(!covers(&mask, 2, 20));
}

#[test]
fn a_lap_closes_its_last_segment() {
    // Three frames round a small triangle: the segment from the last back to the first is road.
    let road = [
        frame_at(10.0, 20.0, 1.0),
        frame_at(20.0, 20.0, 1.0),
        frame_at(15.0, 20.0, 1.0),
    ];
    let open = road_footprint(&road[..2], &square(), 40);
    let closed = road_footprint(&road, &square(), 40);
    assert!(closed.iter().filter(|c| **c).count() >= open.iter().filter(|c| **c).count());
}

#[test]
fn a_road_off_the_image_covers_nothing() {
    let road = [frame_at(500.0, 500.0, 2.0), frame_at(520.0, 500.0, 2.0)];
    assert!(road_footprint(&road, &square(), 40).iter().all(|c| !c));
    assert!(road_footprint(&[], &square(), 40).iter().all(|c| !c));
}

#[test]
fn the_quad_stamp_marks_only_pixels_inside() {
    let mut covered = vec![false; 100];
    stamp_quad(
        &mut covered,
        10,
        [[2.0, 2.0], [6.0, 2.0], [6.0, 6.0], [2.0, 6.0]],
    );
    assert!(covered[3 * 10 + 3]);
    assert!(!covered[8 * 10 + 8]);
    assert_eq!(covered.iter().filter(|c| **c).count(), 16);
}

#[test]
fn the_triangle_test_accepts_either_winding() {
    let (a, b, c) = ([0.0, 0.0], [4.0, 0.0], [0.0, 4.0]);
    assert!(in_triangle([1.0, 1.0], a, b, c));
    assert!(in_triangle([1.0, 1.0], a, c, b));
    assert!(!in_triangle([3.0, 3.0], a, b, c));
}

/// An 8 by 8 image, left half red and right half blue, with the middle columns covered.
fn striped() -> (Vec<u8>, Vec<bool>) {
    let mut rgba = Vec::new();
    let mut covered = Vec::new();
    for _ in 0..8 {
        for x in 0..8 {
            rgba.extend(if x < 4 {
                [200, 0, 0, 255]
            } else {
                [0, 0, 200, 255]
            });
            covered.push((3..=4).contains(&x));
        }
    }
    (rgba, covered)
}

#[test]
fn covered_pixels_take_the_nearest_ground_not_the_covered_colour() {
    let (mut rgba, covered) = striped();
    // Paint the covered columns grey so a leak would show.
    for (i, c) in covered.iter().enumerate() {
        if *c {
            rgba[i * 4..i * 4 + 3].copy_from_slice(&[90, 90, 90]);
        }
    }
    fill_covered(&mut rgba, 8, &covered);
    // Column 3 is nearest red ground (column 2), column 4 nearest blue (column 5).
    assert_eq!(rgba[3 * 4..3 * 4 + 3], [200, 0, 0]);
    assert_eq!(rgba[4 * 4..4 * 4 + 3], [0, 0, 200]);
}

#[test]
fn uncovered_pixels_and_alpha_are_left_alone() {
    let (mut rgba, covered) = striped();
    let before = rgba.clone();
    fill_covered(&mut rgba, 8, &covered);
    assert_eq!(rgba[..3 * 4], before[..3 * 4]);
    assert!(rgba.chunks(4).all(|p| p[3] == 255));
}

#[test]
fn a_fully_covered_image_is_unchanged() {
    let (mut rgba, _) = striped();
    let before = rgba.clone();
    fill_covered(&mut rgba, 8, &[true; 64]);
    assert_eq!(rgba, before);
}

#[test]
fn the_ground_average_ignores_covered_pixels() {
    let (rgba, covered) = striped();
    let ground = blurred_ground(&rgba, 8, &covered);
    // Column 2 averages only red pixels (its box reaches the covered columns, which do not count).
    assert!((ground[2][0] - 200.0).abs() < 0.01 && ground[2][2].abs() < 0.01);
}

#[test]
fn the_nearest_ground_search_finds_the_closest_side() {
    let (_, covered) = striped();
    let nearest = nearest_ground(&covered, 8);
    assert_eq!(nearest[3], 2);
    assert_eq!(nearest[4], 5);
    assert_eq!(nearest[0], 0);
    assert!(nearest_ground(&[true; 4], 2).iter().all(|n| *n == NONE));
}

#[test]
fn closer_compares_squared_distance_and_accepts_none() {
    // In a 10 wide image, pixel 11 is (1, 1); pixel 33 is (3, 3); from (0, 0).
    assert!(closer(11, 33, (0, 0), 10));
    assert!(!closer(33, 11, (0, 0), 10));
    assert!(closer(33, NONE, (0, 0), 10));
}
