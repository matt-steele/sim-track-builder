//! The frames a detailed wall is built in: at each cross-section, where the road-facing
//! face's top is, which way is across the wall and where the foot is.

use crate::math::Vec3;
use crate::wall::{WALL_SINK_M, WallSection};

/// A cross-section's frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Frame {
    /// The top of the road-facing face.
    pub top: Vec3,
    /// Level unit vector from the road-facing face to the far face.
    pub across: Vec3,
    /// How far across the wall is, metres.
    pub width_m: f64,
    /// Height of the wall's foot (below the lower ground).
    pub foot_y: f64,
    /// Distance along the wall, metres.
    pub along_m: f64,
}

impl Frame {
    /// The point `out_m` across from the road-facing face and `drop_m` below its top;
    /// an infinite drop is the foot.
    pub fn at(&self, out_m: f64, drop_m: f64) -> Vec3 {
        let y = if drop_m.is_finite() {
            self.top.y - drop_m
        } else {
            self.foot_y
        };
        let level = self.top + self.across * out_m;
        Vec3::new(level.x, y, level.z)
    }

    /// The frame `t` (0 to 1) of the way from `self` to `next`.
    pub fn lerp(&self, next: &Self, t: f64) -> Self {
        Self {
            top: self.top.lerp(next.top, t),
            across: self.across.lerp(next.across, t).normalized(),
            width_m: self.width_m + (next.width_m - self.width_m) * t,
            foot_y: self.foot_y + (next.foot_y - self.foot_y) * t,
            along_m: self.along_m + (next.along_m - self.along_m) * t,
        }
    }
}

/// The frame of each of `sections` standing on `ground`, `height_m` above its higher side.
pub(super) fn frames(
    sections: &[WallSection],
    height_m: f64,
    ground: &dyn Fn(Vec3) -> f64,
) -> Vec<Frame> {
    sections
        .iter()
        .map(|s| {
            let (near_y, far_y) = (ground(s.near), ground(s.far));
            let level = Vec3::new(s.far.x - s.near.x, 0.0, s.far.z - s.near.z);
            Frame {
                top: Vec3::new(s.near.x, near_y.max(far_y) + height_m, s.near.z),
                across: level.normalized(),
                width_m: level.length(),
                foot_y: near_y.min(far_y) - WALL_SINK_M,
                along_m: s.along_m,
            }
        })
        .collect()
}

/// The wall's length along its road-facing face, metres.
pub(super) fn length_m(frames: &[Frame]) -> f64 {
    frames.last().map_or(0.0, |f| f.along_m)
}

/// The frame `along_m` along the wall (clamped to its ends) and the level unit vector
/// the wall runs in there.
pub(super) fn frame_at(frames: &[Frame], along_m: f64) -> (Frame, Vec3) {
    let last = frames.len() - 1;
    // Step 1: the section pair the distance falls between.
    let k = frames
        .iter()
        .position(|f| f.along_m > along_m)
        .unwrap_or(last)
        .max(1);
    let (a, b) = (&frames[k - 1], &frames[k]);
    let span = (b.along_m - a.along_m).max(f64::EPSILON);
    let t = ((along_m - a.along_m) / span).clamp(0.0, 1.0);
    // Step 2: the run direction is the segment's, level.
    let run = Vec3::new(b.top.x - a.top.x, 0.0, b.top.z - a.top.z).normalized();
    (a.lerp(b, t), run)
}

#[cfg(test)]
mod tests;
