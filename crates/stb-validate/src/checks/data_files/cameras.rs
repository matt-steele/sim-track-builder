//! The replay camera sets (`data/cameras*.ini`): the header's count matches the
//! `[CAMERA_n]` sections, and each camera has a real zoom and a lap range inside 0 to 1.

use crate::check::Finding;
use crate::ini::Section;
use crate::track::TrackFolder;

/// Folder holding the camera sets.
const DATA_DIR: &str = "data/";
/// File name prefix of a camera set (`cameras.ini`, `cameras_1.ini`, ...).
const FILE_PREFIX: &str = "cameras";
/// File name suffix.
const FILE_SUFFIX: &str = ".ini";
/// The header section.
const HEADER: &str = "HEADER";
/// Header key holding the number of cameras.
const COUNT_KEY: &str = "CAMERA_COUNT";

/// Whether `path` is a camera set file directly under `data/`.
fn is_camera_set(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.strip_prefix(DATA_DIR).is_some_and(|name| {
        !name.contains('/') && name.starts_with(FILE_PREFIX) && name.ends_with(FILE_SUFFIX)
    })
}

/// Checks one camera section's zoom and in/out points.
fn check_camera(path: &str, index: usize, camera: &Section, out: &mut Vec<Finding>) {
    // A zoom must be positive; the lap range must be ordered and inside the lap.
    for key in ["MIN_FOV", "MAX_FOV"] {
        if !camera.number(key).is_some_and(|v| v > 0.0) {
            out.push(Finding::error(
                path,
                format!("CAMERA_{index} {key} must be a positive number"),
            ));
        }
    }
    let (from, to) = (camera.number("IN_POINT"), camera.number("OUT_POINT"));
    let inside = |v: Option<f64>| v.is_some_and(|v| (0.0..=1.0).contains(&v));
    if !(inside(from) && inside(to) && from <= to) {
        out.push(Finding::error(
            path,
            format!("CAMERA_{index} needs IN_POINT and OUT_POINT from 0 to 1, in order"),
        ));
    }
}

/// Checks every camera set in the folder.
pub(super) fn check_cameras(track: &TrackFolder, out: &mut Vec<Finding>) {
    for path in track.files().filter(|f| is_camera_set(f)) {
        // Parse errors are reported with the other ini files.
        let Ok(ini) = track.ini(path) else {
            continue;
        };
        // Count the numbered camera sections, which run from CAMERA_0 without a gap.
        let mut found = 0;
        while let Some(camera) = ini.section(&format!("CAMERA_{found}")) {
            check_camera(path, found, camera, out);
            found += 1;
        }
        let declared = ini.section(HEADER).and_then(|h| h.number(COUNT_KEY));
        if declared != Some(found as f64) {
            out.push(Finding::error(
                path,
                format!("{COUNT_KEY} must equal the {found} [CAMERA_n] sections"),
            ));
        }
    }
}

#[cfg(test)]
mod tests;
