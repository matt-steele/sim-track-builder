//! Places the replay cameras of `data/cameras.ini` along the lap (T-040, EXP-9).
//!
//! The lap is cut into equal spans, one fixed camera each. A camera stands beside the
//! road near the start of its span, high enough to see over the kerbs, and looks at the
//! road further along the same span, so a car comes into view, passes and leaves while
//! the replay uses that camera. Cameras alternate sides of the road for variety.

use super::error::ExportError;
use crate::acdata::CameraView;
use crate::math::{UP, Vec3};
use crate::track::Centreline;

/// Name of the camera set in AC's replay camera list.
pub const CAMERA_SET_NAME: &str = "Tv 1";
/// Where in its span a camera stands, as a fraction of the span.
const STAND_FRACTION: f64 = 0.3;
/// Where in its span a camera aims, as a fraction of the span.
const AIM_FRACTION: f64 = 0.7;

/// How the replay cameras are placed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPlan {
    /// Wanted lap length per camera, metres; the camera count follows from it.
    pub spacing_m: f64,
    /// Fewest cameras, however short the lap.
    pub min_count: usize,
    /// Most cameras, however long the lap.
    pub max_count: usize,
    /// How far beyond the road's edge a camera stands, metres.
    pub offset_m: f64,
    /// How high a camera is above the ground there, metres.
    pub height_m: f64,
    /// Field of view, degrees.
    pub fov_deg: f64,
}

impl Default for CameraPlan {
    /// A camera every 250 m (4 to 24 of them), 12 m off the road and 6 m up, 30° wide.
    fn default() -> Self {
        Self {
            spacing_m: 250.0,
            min_count: 4,
            max_count: 24,
            offset_m: 12.0,
            height_m: 6.0,
            fov_deg: 30.0,
        }
    }
}

impl CameraPlan {
    /// Checks the plan is usable.
    ///
    /// # Errors
    /// [`ExportError::BadSetting`] naming what is wrong.
    pub fn validate(&self) -> Result<(), ExportError> {
        // Positive finite sizes, and a count range that holds at least one camera.
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if !positive(self.spacing_m) {
            return Err(ExportError::BadSetting("camera spacing"));
        }
        if !(positive(self.fov_deg) && self.fov_deg < 180.0) {
            return Err(ExportError::BadSetting("camera field of view"));
        }
        if !(self.offset_m.is_finite() && self.offset_m >= 0.0 && self.height_m.is_finite()) {
            return Err(ExportError::BadSetting("camera position"));
        }
        if self.min_count == 0 || self.min_count > self.max_count {
            return Err(ExportError::BadSetting("camera count"));
        }
        Ok(())
    }

    /// How many cameras a lap of `length_m` gets.
    #[must_use]
    pub fn count_for(&self, length_m: f64) -> usize {
        // Round to the nearest whole spacing, then keep inside the allowed range.
        let wanted = (length_m / self.spacing_m).round();
        let wanted = if wanted.is_finite() && wanted > 0.0 {
            wanted as usize
        } else {
            0
        };
        wanted.clamp(self.min_count, self.max_count)
    }
}

/// The unit direction of the top of the picture: world up made square to `forward`.
fn up_for(forward: Vec3) -> Vec3 {
    (UP - forward * UP.dot(forward)).normalized()
}

/// Camera `index` of `count`, standing near the start of its span of the lap.
fn camera_at(line: &Centreline, plan: &CameraPlan, index: usize, count: usize) -> CameraView {
    // The span of the lap this camera covers, as fractions and as distances.
    let span = 1.0 / count as f64;
    let from = index as f64 * span;
    let length = line.length();
    let frame = line.sample_at((from + span * STAND_FRACTION) * length);
    let target = line
        .sample_at((from + span * AIM_FRACTION) * length)
        .position;
    // Alternate sides: even cameras on the left (towards `side`), odd on the right.
    let lateral = if index.is_multiple_of(2) {
        frame.half_width_left + plan.offset_m
    } else {
        -(frame.half_width_right + plan.offset_m)
    };
    let position = frame.ground_point(lateral) + UP * plan.height_m;
    let forward = (target - position).normalized();
    CameraView {
        name: (index + 1).to_string(),
        position,
        forward,
        up: up_for(forward),
        fov_deg: plan.fov_deg,
        in_point: from,
        out_point: from + span,
    }
}

/// The replay cameras for `line`: equal spans of the lap, one camera each.
///
/// # Errors
/// [`ExportError::BadSetting`] if `plan` is not usable.
pub fn plan_cameras(line: &Centreline, plan: &CameraPlan) -> Result<Vec<CameraView>, ExportError> {
    plan.validate()?;
    let count = plan.count_for(line.length());
    Ok((0..count)
        .map(|index| camera_at(line, plan, index, count))
        .collect())
}

#[cfg(test)]
mod tests;
