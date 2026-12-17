//! Unit tests for the land round an open road that passes over itself (T-220).

use super::*;
use crate::math::Vec3;
use crate::track::Frame;

/// An open road along X at 0 m, a detour, then back over it along Z at 8 m, every 2 m.
fn crossing_road() -> Centreline {
    let frame = |x: f64, y: f64, z: f64, forward: Vec3, distance: f64| {
        Frame::flat(Vec3::new(x, y, z), forward, distance, 5.0, 5.0)
    };
    let (east, south) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
    let mut frames: Vec<Frame> = (-40..=40)
        .map(|i| frame(f64::from(i) * 2.0, 0.0, 0.0, east, 0.0))
        .collect();
    frames.push(frame(300.0, 8.0, 300.0, south, 0.0));
    frames.extend((-40..=40).map(|i| frame(0.0, 8.0, -f64::from(i) * 2.0, south, 0.0)));
    // Distances along the road, as the exported lap has them.
    let mut along = 0.0;
    for i in 1..frames.len() {
        let (a, b) = (frames[i - 1].position, frames[i].position);
        along += (b.x - a.x).hypot(b.z - a.z);
        frames[i].distance = along;
    }
    Centreline::open(frames).unwrap()
}

#[test]
fn an_open_road_over_itself_leaves_the_land_room_under_its_deck() {
    let mut sources = LandSources::default();
    add_road(&mut sources, &crossing_road(), &KerbBands::default());
    // The deck is passed under; the ground either side of it is still the road's.
    assert_eq!(sources.decks.len(), 1);
    assert!(!sources.holes.is_empty());
}
