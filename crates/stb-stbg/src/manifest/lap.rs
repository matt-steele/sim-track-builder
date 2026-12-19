//! Manifest parts tied to driving the lap: racing line, timing, spawns and cameras.
//! Lap data uses distance along the racing line, never a world position alone (STBG-3).

use serde::{Deserialize, Serialize};

use super::WorldPos;

/// The racing line, sampled from the finished road (STBG-FR-5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RacingLine {
    /// Nominal distance between samples in metres.
    pub spacing_m: f64,
    /// Samples from the start line, never going backwards.
    pub samples: Vec<LineSample>,
}

/// One racing line sample.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineSample {
    /// Metres along the line from the start line.
    pub distance_m: f64,
    /// World position.
    pub position: WorldPos,
    /// Unit direction of travel.
    pub forward: [f64; 3],
    /// Unit road normal.
    pub up: [f64; 3],
}

/// Timing gates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timing {
    /// Gates in any order.
    pub gates: Vec<Gate>,
}

/// What a timing gate does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)] // The names are the documentation; FORMAT.md lists them.
pub enum GateKind {
    StartFinish,
    Sector,
    PitIn,
    PitOut,
    Finish,
}

/// A timing line across the track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    /// Gate id.
    pub id: String,
    /// What it does.
    pub kind: GateKind,
    /// Metres along the racing line.
    pub distance_m: f64,
    /// World position of its left end, facing forward.
    pub left: WorldPos,
    /// World position of its right end.
    pub right: WorldPos,
}

/// Where a spawn point is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)] // The names are the documentation; FORMAT.md lists them.
pub enum SpawnKind {
    Grid,
    Pit,
    Hotlap,
}

/// A place a car starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    /// Grid, pit box or hotlap start.
    pub kind: SpawnKind,
    /// Position in its kind, from 0.
    pub index: u32,
    /// World position.
    pub position: WorldPos,
    /// Unit direction the car faces.
    pub forward: [f64; 3],
}

/// A trackside camera.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    /// Camera id.
    pub id: String,
    /// World position.
    pub position: WorldPos,
    /// Unit view direction.
    pub forward: [f64; 3],
    /// Vertical field of view.
    pub fov_deg: f64,
}
