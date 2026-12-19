//! The racing line as a camera path (T-045, STBG-24): the road surface under the line,
//! sampled every [`PATH_STEP_M`] with its up, so the eyes follow elevation, profile and
//! banking. There is no vehicle simulation. Positions are AC1 world metres (Y up).

use super::state::Editor;
use crate::camera_path::{CameraPath, Marker, MarkerKind, PATH_STEP_M, PathKind, PathSample};
use crate::line::{LinePoint, RacingLine};
use crate::surface::lift_frames;

/// The `(track distance, offset)` of the line `s` metres along `line`, blended between the two
/// samples either side. A circuit wraps; an open line holds its ends. `lap_m` is the track's length, used to
/// blend the track distance across the start line.
fn point_on(line: &RacingLine, s: f64, closed: bool, lap_m: f64) -> Option<(f64, f64)> {
    // Step 1: bring `s` onto the line.
    let last = line.points.len().checked_sub(1)?;
    let s = if closed {
        s.rem_euclid(line.length_m)
    } else {
        s.clamp(0.0, line.length_m)
    };
    // Step 2: the samples either side (the line's samples are in increasing `s`).
    let after = line.points.partition_point(|p| p.s <= s).min(last);
    let (a, b) = (&line.points[after.saturating_sub(1)], &line.points[after]);
    let t = if b.s > a.s {
        ((s - a.s) / (b.s - a.s)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // Step 3: blend the track distance the short way round, and the offset.
    Some((
        blend_distance(a, b, t, closed, lap_m),
        a.offset_m + (b.offset_m - a.offset_m) * t,
    ))
}

/// Track distance `t` of the way from `a` to `b`, going the short way across the start line.
fn blend_distance(a: &LinePoint, b: &LinePoint, t: f64, closed: bool, lap_m: f64) -> f64 {
    // A jump of more than half a lap between neighbours is the start line, not a long step.
    let mut delta = b.track_s - a.track_s;
    if closed && lap_m > 0.0 {
        delta -= lap_m * (delta / lap_m).round();
    }
    let s = a.track_s + delta * t;
    if closed { s.rem_euclid(lap_m) } else { s }
}

impl Editor {
    /// The racing line as a camera path, with its start line marked. `None` when the line
    /// has no points or the road is degenerate.
    #[must_use]
    pub fn racing_line_path(&self) -> Option<CameraPath> {
        // Step 1: the places along the line to sample, as track distance and offset.
        let layout = self.layout();
        let line = self.racing_line();
        let places: Vec<(f64, f64, f64)> = sample_distances(line.length_m)
            .into_iter()
            .map(|s| Some((s, point_on(line, s, layout.closed, layout.length_m)?)))
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .map(|(s, (track_s, offset))| (s, track_s, offset))
            .collect();
        // Step 2: raise the road's frames at those places onto the surface in one go.
        let flats: Vec<_> = places
            .iter()
            .map(|(_, track_s, _)| layout.track_at(*track_s).frame())
            .collect();
        let frames = lift_frames(&flats, &self.road_surface().ok()?);
        // Step 3: read the surface under the line off each frame.
        let samples = places
            .iter()
            .zip(&frames)
            .map(|((s, _, offset), frame)| PathSample {
                s: *s,
                surface: frame.point_at(*offset),
                up: frame.normal_at(*offset),
            })
            .collect();
        let start = Marker {
            s: 0.0,
            kind: MarkerKind::StartFinish,
            label: START_LABEL.to_owned(),
        };
        CameraPath::new(PathKind::RacingLine, layout.closed, samples, vec![start])
    }

    /// The distance along the racing line of track distance `track_s`: that of the nearest
    /// line point, going the short way across the start line of a circuit.
    #[must_use]
    pub fn line_distance_at(&self, track_s: f64) -> Option<f64> {
        let layout = self.layout();
        let gap = |p: &LinePoint| {
            let d = (p.track_s - track_s).abs();
            if layout.closed {
                d.min(layout.length_m - d)
            } else {
                d
            }
        };
        self.racing_line()
            .points
            .iter()
            .min_by(|a, b| gap(a).total_cmp(&gap(b)))
            .map(|p| p.s)
    }
}

/// Distances from 0 to `length_m` about [`PATH_STEP_M`] apart, ending exactly at the length.
fn sample_distances(length_m: f64) -> Vec<f64> {
    let count = (length_m / PATH_STEP_M).ceil().max(1.0) as usize;
    (0..=count)
        .map(|i| length_m * i as f64 / count as f64)
        .collect()
}

/// The label of the start line marker.
const START_LABEL: &str = "S/F";

#[cfg(test)]
mod tests;
