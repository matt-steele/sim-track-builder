//! Finding the pit lane's places on the built main track: element id plus fraction
//! to a centreline distance, and poses beside the track at a sideways offset.

use super::spec::{Side, TrackPoint};
use crate::layout::{Layout, LayoutSample, Pose, offset_point};

/// The centreline distance of `point` on `track`, metres, or `None` when its element
/// is not in `ids` (the main track's element ids, in order).
#[must_use]
pub fn station_of(point: &TrackPoint, ids: &[String], track: &Layout) -> Option<f64> {
    let index = ids.iter().position(|id| *id == point.element)?;
    let start = *track.element_starts.get(index)?;
    Some(start + point.fraction * track.element_length_m(index))
}

/// The track at distance `s`, wrapping round a closed circuit and clamping an open layout.
#[must_use]
pub fn track_at_wrapped(track: &Layout, s: f64) -> LayoutSample {
    let s = if track.closed && track.length_m > 0.0 {
        s.rem_euclid(track.length_m)
    } else {
        s
    };
    track.track_at(s)
}

/// The pose `beyond_edge_m` outside the track's edge on `side`, at distance `s`,
/// heading along the track. Negative `beyond_edge_m` is inside the edge.
#[must_use]
pub fn beside_track(track: &Layout, s: f64, side: Side, beyond_edge_m: f64) -> Pose {
    let sample = track_at_wrapped(track, s);
    let offset = side.sign() * (sample.half_width + beyond_edge_m);
    let (x, y) = offset_point(&sample.pose, offset);
    Pose {
        x,
        y,
        heading: sample.pose.heading,
    }
}

#[cfg(test)]
mod tests;
