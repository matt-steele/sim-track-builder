//! The preview camera's paths (T-045, STBG-24) as the session offers them: which routes the
//! track has (racing line, pit lane, pit stop run) and each as a self-contained path.
//! World metres, Y up.

use stb_core::camera_path::{CameraPath, DRIVER_EYE_HEIGHT_M, PathKind};

use super::Session;

impl Session {
    /// The eye height the driver's camera starts with, metres above the road.
    #[must_use]
    pub fn drive_eye_height() -> f64 {
        DRIVER_EYE_HEIGHT_M
    }

    /// The routes this track offers, as `(id, label)` in menu order: the racing line, and
    /// the pit lane and a pit stop run when the track has a pit lane that builds.
    #[must_use]
    pub fn camera_path_kinds(&self) -> Vec<(&'static str, &'static str)> {
        self.editor
            .camera_path_kinds()
            .into_iter()
            .map(|k| (k.id(), k.label()))
            .collect()
    }

    /// The camera path with `id`, or `None` for an unknown id or a route the track lacks.
    #[must_use]
    pub fn camera_path(&self, id: &str) -> Option<CameraPath> {
        self.editor.camera_path(PathKind::from_id(id)?)
    }
}

#[cfg(test)]
mod tests;
