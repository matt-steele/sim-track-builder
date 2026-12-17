//! The files the game's sessions read beside the AI line: the hotlap challenge's
//! checkpoints, the pit lane's AI line and the named corners.

use super::{ExportSpec, TrackFile, text_file};
use crate::acdata::{overlays_ini, sections_ini, write_pit_lane};
use crate::export::error::ExportError;
use crate::export::paths::{OVERLAYS_INI, PIT_LANE, SECTIONS_INI};
use crate::scene::time_attack_checkpoints;
use crate::track::Centreline;

/// `data/overlays.ini` always, `ai/pit_lane.ai` when `spec` has a pit lane AI line, and
/// `data/sections.ini` when it has named corners, for the road `line`.
///
/// # Errors
/// [`ExportError::Ai`] if the pit lane's AI line cannot be written.
pub(super) fn session_files(
    line: &Centreline,
    spec: &ExportSpec,
) -> Result<Vec<TrackFile>, ExportError> {
    // Without checkpoints AC's hotlap challenge crashes while it sets up (T-193).
    let checkpoints = time_attack_checkpoints(line, &spec.scene);
    let mut files = vec![text_file(OVERLAYS_INI, overlays_ini(&checkpoints))];
    // The pit lane's AI line, when the track has one.
    if let Some(pit) = &spec.pit_ai {
        files.push(TrackFile {
            path: PIT_LANE.to_owned(),
            bytes: write_pit_lane(&pit.path, &spec.ai, Some(pit.limit))?,
        });
    }
    // The named corners, when there are any, so they show on the timing screen.
    if !spec.sections.is_empty() {
        files.push(text_file(SECTIONS_INI, sections_ini(&spec.sections)));
    }
    Ok(files)
}

#[cfg(test)]
mod tests;
