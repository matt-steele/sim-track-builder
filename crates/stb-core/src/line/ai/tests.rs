//! Unit tests for the racing line's AI frames.

use super::*;
use crate::line::test_support::{line, one_corner, oval};

#[test]
fn a_circuit_line_starts_nearest_the_start_and_carries_edge_distances() {
    let l = oval();
    let racing = line(&l);
    // Start the AI line half way round the lap.
    let half = racing.points[racing.points.len() / 2];
    let start = to_world(half.x, half.y);
    let ai = ai_centreline(&l, &racing, start).unwrap();
    // The repeated closing point is dropped; the first frame is the chosen point.
    assert_eq!(ai.len(), racing.points.len() - 1);
    assert_eq!(ai.length(), racing.length_m);
    let first = &ai.frames()[0];
    assert_eq!((first.distance, first.position), (0.0, start));
    // Edges: the offset is positive to the left, and the two add up to the track width.
    let p = half;
    let width = 2.0 * l.track_at(p.track_s).half_width;
    assert!((first.half_width_left - (width / 2.0 - p.offset_m)).abs() < 1e-9);
    assert!((first.width() - width).abs() < 1e-9);
    // Distances climb round the lap and stay inside it.
    assert!(
        ai.frames()
            .windows(2)
            .all(|w| w[0].distance <= w[1].distance)
    );
    // The side vector is the line's left normal.
    let (sin, cos) = p.heading.sin_cos();
    assert!((first.side - to_world(-sin, cos)).length() < 1e-9);
}

#[test]
fn an_open_line_drops_only_its_end_and_an_empty_one_is_refused() {
    let l = one_corner();
    let racing = line(&l);
    let ai = ai_centreline(&l, &racing, Vec3::new(0.0, 0.0, 0.0)).unwrap();
    assert_eq!(ai.len(), racing.points.len() - 1);
    let empty = RacingLine {
        points: Vec::new(),
        length_m: 1.0,
        handles: Vec::new(),
    };
    assert_eq!(
        ai_centreline(&l, &empty, Vec3::new(0.0, 0.0, 0.0)),
        Err(CentrelineError::Empty)
    );
}
