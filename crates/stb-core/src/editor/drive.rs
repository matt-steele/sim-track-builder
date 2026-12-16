//! The driver's-eye camera pose along the racing line (T-045): where an eye a little above
//! the road is, which way it looks and which way is up, at any distance along the line.
//! There is no vehicle simulation: the pose is read straight off the road surface (elevation,
//! profile and banking), so the camera climbs, crests and leans with the road.
//! Positions are AC1 world metres (Y up), as the export and the preview use.

use super::state::Editor;
use crate::line::{LinePoint, RacingLine};
use crate::math::Vec3;

/// Height of the driver's eyes above the road surface, metres: a low race-car seat.
pub const DRIVER_EYE_HEIGHT_M: f64 = 0.95;
/// Half the span of line the heading is measured over, metres: long enough to smooth the
/// line's sample spacing, short enough to turn with each corner.
pub const HEADING_SPAN_M: f64 = 3.0;

/// Where the driver's eyes are and how they are oriented.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrivePose {
    /// The eyes' position, world metres.
    pub eye: Vec3,
    /// Unit direction of travel, including the road's climb.
    pub forward: Vec3,
    /// Unit vector up from the road surface (leaning with banking and camber).
    pub up: Vec3,
}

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
    /// Length of the racing line, metres: the distance the driver's camera can travel.
    #[must_use]
    pub fn drive_length(&self) -> f64 {
        self.racing_line().length_m
    }

    /// The road surface point under the racing line `s` metres along it, and the surface's up
    /// there. `None` for a line with no points or a degenerate road.
    fn line_surface(&self, s: f64) -> Option<(Vec3, Vec3)> {
        // Find where the line is on the road, then read the surface at that offset.
        let layout = self.layout();
        let (track_s, offset) = point_on(self.racing_line(), s, layout.closed, layout.length_m)?;
        let frame = self.road_frame_at(track_s).ok()?;
        Some((frame.point_at(offset), frame.normal_at(offset)))
    }

    /// The driver's eye pose `s` metres along the racing line, with the eyes `eye_height_m`
    /// above the road. A circuit wraps past its end; an open track holds its ends.
    /// `None` when the line has no points.
    #[must_use]
    pub fn drive_pose(&self, s: f64, eye_height_m: f64) -> Option<DrivePose> {
        // Step 1: the point on the road and its up.
        let (surface, up) = self.line_surface(s)?;
        // Step 2: face along the line, measured over a short span either side.
        let (behind, _) = self.line_surface(s - HEADING_SPAN_M)?;
        let (ahead, _) = self.line_surface(s + HEADING_SPAN_M)?;
        let forward = (ahead - behind).normalized();
        // Step 3: lift the eyes off the surface along its up.
        Some(DrivePose {
            eye: surface + up * eye_height_m,
            forward,
            up,
        })
    }
}

#[cfg(test)]
mod tests;
