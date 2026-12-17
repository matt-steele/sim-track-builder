//! The files the game's sessions read beside the AI line: the hotlap challenge's
//! checkpoints and ideal line, the pit lane's AI line and the named corners.

use super::{ExportSpec, TrackFile, text_file};
use crate::acdata::{
    ideal_stretch, overlays_ini, racing_line_points, sections_ini, write_ideal_line, write_pit_lane,
};
use crate::export::error::ExportError;
use crate::export::paths::{IDEAL_LINE, OVERLAYS_INI, PIT_LANE, SECTIONS_INI};
use crate::math::Vec3;
use crate::scene::time_attack_checkpoints;
use crate::track::Centreline;

/// `data/ideal_line.ai`: the racing line along `ai_line` over the timed run of the road
/// `line`, starting at `start` (the first checkpoint): once round a lap, or to the
/// finish gate of a point-to-point road.
///
/// # Errors
/// [`ExportError::Ai`] if the racing line cannot be sampled or the run is too short.
fn ideal_line_file(
    line: &Centreline,
    ai_line: &Centreline,
    spec: &ExportSpec,
    start: Vec3,
) -> Result<TrackFile, ExportError> {
    let points = racing_line_points(ai_line, &spec.ai)?;
    let finish = spec.scene.ends.map(|e| line.sample_at(e.finish_m).position);
    Ok(TrackFile {
        path: IDEAL_LINE.to_owned(),
        bytes: write_ideal_line(&ideal_stretch(&points, start, finish)?)?,
    })
}

/// `data/overlays.ini` and `data/ideal_line.ai` always, `ai/pit_lane.ai` when `spec` has
/// a pit lane AI line, and `data/sections.ini` when it has named corners, for the road
/// `line` driven along `ai_line`.
///
/// # Errors
/// [`ExportError::Ai`] if an AI line cannot be written.
pub(super) fn session_files(
    line: &Centreline,
    ai_line: &Centreline,
    spec: &ExportSpec,
) -> Result<Vec<TrackFile>, ExportError> {
    // Without checkpoints and an ideal line AC's hotlap challenge crashes while it sets
    // up (T-193); the ideal line starts at the first checkpoint.
    let checkpoints = time_attack_checkpoints(line, &spec.scene);
    let start = checkpoints
        .first()
        .map_or(line.frames()[0].position, |c| c.position);
    let mut files = vec![
        text_file(OVERLAYS_INI, overlays_ini(&checkpoints)),
        ideal_line_file(line, ai_line, spec, start)?,
    ];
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
