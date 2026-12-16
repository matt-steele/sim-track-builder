//! The driver's-eye camera along the racing line (T-045) as the session offers it: how far
//! the camera can travel and where the eyes are at any distance. World metres, Y up.

use stb_core::editor::{DRIVER_EYE_HEIGHT_M, DrivePose};

use super::Session;

impl Session {
    /// The eye height the driver's camera starts with, metres above the road.
    #[must_use]
    pub fn drive_eye_height() -> f64 {
        DRIVER_EYE_HEIGHT_M
    }

    /// How far the driver's camera can travel, metres: the racing line's length.
    #[must_use]
    pub fn drive_length(&self) -> f64 {
        self.editor.drive_length()
    }

    /// The driver's eyes `s` metres along the racing line, `eye_height_m` above the road.
    #[must_use]
    pub fn drive_pose(&self, s: f64, eye_height_m: f64) -> Option<DrivePose> {
        self.editor.drive_pose(s, eye_height_m)
    }
}

#[cfg(test)]
mod tests;
