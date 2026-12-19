//! The camera's named routes through the editor's track (STBG-24): the racing line, the
//! pit lane, and a pit stop run that joins them. Each is a self-contained
//! [`CameraPath`], so the camera needs no live editor to ride it.

use super::state::Editor;
use crate::camera_path::{CameraPath, Marker, MarkerKind, PathKind, PathSample};
use crate::pit::PitShape;
use crate::scene::PitScene;

/// How much main straight a pit stop run shows before the entry and after the exit, metres.
pub const PIT_RUN_LEAD_M: f64 = 150.0;
/// Labels of the pit markers that are not boxes.
const ENTRY_LABEL: &str = "Entry";
/// The label of the pit exit marker.
const EXIT_LABEL: &str = "Exit";
/// The label of the pit speed limit's start.
const LIMIT_START_LABEL: &str = "Limit";
/// The label of the pit speed limit's end.
const LIMIT_END_LABEL: &str = "Limit ends";

impl Editor {
    /// The camera path of `kind`, `None` when the track lacks what it needs (a racing
    /// line, or a pit lane that builds).
    #[must_use]
    pub fn camera_path(&self, kind: PathKind) -> Option<CameraPath> {
        match kind {
            PathKind::RacingLine => self.racing_line_path(),
            PathKind::PitLane => self.pit_lane_path(),
            PathKind::PitRun => self.pit_run_path(),
        }
    }

    /// The kinds of path this track offers, in menu order.
    #[must_use]
    pub fn camera_path_kinds(&self) -> Vec<PathKind> {
        let pit = self.pit_scene().is_some();
        PathKind::ALL
            .into_iter()
            .filter(|k| pit || !k.has_pit())
            .collect()
    }

    /// The pit lane from entry merge to exit merge, marked with its entry, numbered boxes,
    /// speed limit and exit.
    #[must_use]
    pub fn pit_lane_path(&self) -> Option<CameraPath> {
        let (scene, shape) = self.pit_scene_and_shape()?;
        lane_path(&scene, &shape)
    }

    /// A pit stop: [`PIT_RUN_LEAD_M`] of racing line before the entry, the lane, and the
    /// same after the exit. The lane's own markers and the entry and exit come with it.
    #[must_use]
    pub fn pit_run_path(&self) -> Option<CameraPath> {
        // Step 1: the lane, and where its two ends meet the racing line.
        let lane_path = self.pit_lane_path()?;
        let (_, shape) = self.pit_scene_and_shape()?;
        let track = self.racing_line_path()?;
        let entry = self.line_distance_at(shape.entry_track_s)?;
        let exit = self.line_distance_at(shape.exit_track_s)?;
        // Step 2: the track leading in and the track leading out.
        let before = track.stretch(PathKind::PitRun, entry - PIT_RUN_LEAD_M, entry)?;
        let after = track.stretch(PathKind::PitRun, exit, exit + PIT_RUN_LEAD_M)?;
        CameraPath::chain(PathKind::PitRun, &[before, lane_path, after])
    }
}

/// The lane's own frames as a path, with its markers: they are already a fine polyline,
/// and their distances run from the entry merge to the last frame.
fn lane_path(scene: &PitScene, shape: &PitShape) -> Option<CameraPath> {
    // Step 1: each frame's surface point and up, at its plan distance.
    let samples: Vec<PathSample> = scene
        .lane
        .frames()
        .iter()
        .map(|frame| PathSample {
            s: frame.distance,
            surface: frame.point_at(0.0),
            up: frame.normal_at(0.0),
        })
        .collect();
    // Step 2: mark the lane out to its last frame.
    let length = samples.last()?.s - samples.first()?.s;
    CameraPath::new(
        PathKind::PitLane,
        false,
        samples,
        lane_markers(shape, length),
    )
}

/// The lane's markers, held within its `length_m`: entry, each box, the limit's ends, exit.
fn lane_markers(shape: &PitShape, length_m: f64) -> Vec<Marker> {
    let at = |s: f64, kind, label: String| Marker {
        s: s.clamp(0.0, length_m),
        kind,
        label,
    };
    let mut markers = vec![
        at(0.0, MarkerKind::PitEntry, ENTRY_LABEL.to_owned()),
        at(length_m, MarkerKind::PitExit, EXIT_LABEL.to_owned()),
        at(
            shape.limiter.0,
            MarkerKind::SpeedLimit,
            LIMIT_START_LABEL.to_owned(),
        ),
        at(
            shape.limiter.1,
            MarkerKind::SpeedLimit,
            LIMIT_END_LABEL.to_owned(),
        ),
    ];
    markers.extend(
        shape
            .boxes
            .iter()
            .enumerate()
            .map(|(i, b)| at(b.s, MarkerKind::PitBox, (i + 1).to_string())),
    );
    markers
}

#[cfg(test)]
mod tests;
