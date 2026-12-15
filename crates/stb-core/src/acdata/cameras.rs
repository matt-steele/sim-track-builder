//! `data/cameras.ini`: the fixed TV cameras of a replay set (T-040, EXP-9).
//!
//! The layout follows the Mugello reference's `cameras.ini` (version 3): a `[HEADER]`
//! with the camera count and set name, then one `[CAMERA_n]` per camera.

use super::error::{DataError, check_positive};
use super::ini::IniWriter;
use crate::math::Vec3;

/// `cameras.ini` format version Mugello uses.
const FORMAT_VERSION: u32 = 3;
/// Shadow cascade split distances, metres (Mugello's TV cameras).
const SHADOW_SPLITS: [f64; 3] = [1.8, 20.0, 180.0];
/// Nearest drawn distance, metres.
const NEAR_PLANE_M: f64 = 0.1;
/// Farthest drawn distance, metres.
const FAR_PLANE_M: f64 = 7000.0;
/// Lowest auto-exposure, as Mugello.
const MIN_EXPOSURE: f64 = 0.25;
/// Highest auto-exposure, as Mugello.
const MAX_EXPOSURE: f64 = 0.45;
/// Depth-of-field blur factor: off.
const DOF_FACTOR: f64 = 0.0;
/// Depth-of-field range, metres (effectively unlimited, as Mugello).
const DOF_RANGE_M: f64 = 10_000.0;
/// Depth-of-field focus distance: off.
const DOF_FOCUS_M: f64 = 0.0;
/// Manual depth-of-field switch: off.
const DOF_MANUAL: u8 = 0;
/// Rotation of the camera spline: none, since the cameras are fixed.
const SPLINE_ROTATION: f64 = 0.0;
/// Gamma applied to the zoom: none.
const FOV_GAMMA: f64 = 0.0;
/// Seconds a camera spline takes, unused by a fixed camera but written as Mugello does.
const SPLINE_ANIMATION_LENGTH_S: f64 = 15.0;
/// Marks the camera as fixed in place.
const IS_FIXED: u8 = 1;

/// One fixed replay camera.
#[derive(Debug, Clone, PartialEq)]
pub struct CameraView {
    /// Name shown in the replay camera list.
    pub name: String,
    /// Where the camera stands, world metres.
    pub position: Vec3,
    /// Unit direction it looks in.
    pub forward: Vec3,
    /// Unit direction of the top of the picture, square to `forward`.
    pub up: Vec3,
    /// Field of view, degrees (the zoom is fixed, so min and max match).
    pub fov_deg: f64,
    /// Lap fraction (0 to 1) from which the replay uses this camera.
    pub in_point: f64,
    /// Lap fraction (0 to 1) at which the replay leaves this camera.
    pub out_point: f64,
}

/// Text of an AC vector: `x ,y ,z`, as Mugello writes it.
fn vector(v: Vec3) -> String {
    format!("{} ,{} ,{}", v.x, v.y, v.z)
}

/// Checks one camera's numbers are usable.
fn check_camera(camera: &CameraView) -> Result<(), DataError> {
    // Every component finite, a real zoom, and an in-to-out range inside the lap.
    let finite = [camera.position, camera.forward, camera.up]
        .iter()
        .all(|v| v.x.is_finite() && v.y.is_finite() && v.z.is_finite());
    if !finite {
        return Err(DataError::BadNumber("camera position or direction"));
    }
    check_positive(&[("camera field of view", camera.fov_deg)])?;
    let range = 0.0..=1.0;
    if !(range.contains(&camera.in_point)
        && range.contains(&camera.out_point)
        && camera.in_point <= camera.out_point)
    {
        return Err(DataError::BadNumber("camera in and out points"));
    }
    Ok(())
}

/// Writes one `[CAMERA_n]` section.
fn camera_section(ini: &mut IniWriter, index: usize, camera: &CameraView) {
    // Keys in Mugello's order; the splines stay empty because every camera is fixed.
    ini.section(&format!("CAMERA_{index}"))
        .entry("NAME", &camera.name)
        .entry("POSITION", vector(camera.position))
        .entry("FORWARD", vector(camera.forward))
        .entry("UP", vector(camera.up))
        .entry("MIN_FOV", camera.fov_deg)
        .entry("MAX_FOV", camera.fov_deg)
        .entry("IN_POINT", camera.in_point)
        .entry("OUT_POINT", camera.out_point);
    for (i, split) in SHADOW_SPLITS.iter().enumerate() {
        ini.entry(&format!("SHADOW_SPLIT{i}"), split);
    }
    ini.entry("NEAR_PLANE", NEAR_PLANE_M)
        .entry("FAR_PLANE", FAR_PLANE_M)
        .entry("MIN_EXPOSURE", MIN_EXPOSURE)
        .entry("MAX_EXPOSURE", MAX_EXPOSURE)
        .entry("DOF_FACTOR", DOF_FACTOR)
        .entry("DOF_RANGE", DOF_RANGE_M)
        .entry("DOF_FOCUS", DOF_FOCUS_M)
        .entry("DOF_MANUAL", DOF_MANUAL)
        .entry("SPLINE", "")
        .entry("SPLINE_ROTATION", SPLINE_ROTATION)
        .entry("FOV_GAMMA", FOV_GAMMA)
        .entry("SPLINE_ANIMATION_LENGTH", SPLINE_ANIMATION_LENGTH_S)
        .entry("IS_FIXED", IS_FIXED);
}

/// `cameras.ini` text for the camera set `set_name`.
///
/// # Errors
/// [`DataError::BadNumber`] if a camera's position, direction or zoom is not a finite
/// number, or its in and out points are not ordered inside the lap (0 to 1).
pub fn cameras_ini(set_name: &str, cameras: &[CameraView]) -> Result<String, DataError> {
    cameras.iter().try_for_each(check_camera)?;
    // The header counts the cameras, then each camera follows in order.
    let mut ini = IniWriter::default();
    ini.section("HEADER")
        .entry("VERSION", FORMAT_VERSION)
        .entry("CAMERA_COUNT", cameras.len())
        .entry("SET_NAME", set_name);
    for (index, camera) in cameras.iter().enumerate() {
        camera_section(&mut ini, index, camera);
    }
    Ok(ini.finish())
}

#[cfg(test)]
mod tests;
