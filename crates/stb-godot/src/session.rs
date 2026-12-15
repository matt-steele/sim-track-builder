//! The editing session behind the Godot UI: the track being edited, a preview of
//! it, and export. Plain Rust with no Godot types, so it is fully unit tested;
//! `lib.rs` only forwards calls to it.

use std::path::Path;

use stb_core::export::{ExportSpec, build_track_files, verify, write_files};
use stb_core::track::{Centreline, CentrelineSource, OvalSpec, Turn};

/// UI index of the centre line.
pub const EDGE_CENTRE: i64 = 0;
/// UI index of the left edge.
pub const EDGE_LEFT: i64 = 1;
/// UI index of the right edge.
pub const EDGE_RIGHT: i64 = 2;

/// Range the UI offers for the straight length, metres.
pub const STRAIGHT_RANGE_M: (f64, f64) = (100.0, 3000.0);
/// Range the UI offers for the turn radius, metres.
pub const RADIUS_RANGE_M: (f64, f64) = (30.0, 600.0);
/// Range the UI offers for the road width, metres.
pub const WIDTH_RANGE_M: (f64, f64) = (6.0, 30.0);

/// One oval setting as the UI shows it: its value now and its slider range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setting {
    /// The label the UI shows.
    pub label: &'static str,
    /// Current value, metres.
    pub value: f64,
    /// Lowest value offered, metres.
    pub min: f64,
    /// Highest value offered, metres.
    pub max: f64,
}

/// An error as the text the UI shows.
fn describe(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Which edge of the road a preview line follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// The middle of the road.
    Centre,
    /// The edge on the frame's side vector.
    Left,
    /// The opposite edge.
    Right,
}

impl Edge {
    /// The edge for the index the UI passes: 0 centre, 1 left, 2 right.
    ///
    /// # Errors
    /// A message for any other number.
    pub fn from_index(index: i64) -> Result<Self, String> {
        match index {
            EDGE_CENTRE => Ok(Self::Centre),
            EDGE_LEFT => Ok(Self::Left),
            EDGE_RIGHT => Ok(Self::Right),
            other => Err(format!("unknown edge {other}")),
        }
    }
}

/// A track being edited: its settings and the geometry built from them.
#[derive(Debug, Clone)]
pub struct Session {
    /// The oval's settings.
    oval: OvalSpec,
    /// The geometry for `oval`, rebuilt on every change.
    line: Centreline,
}

impl Default for Session {
    /// A session holding the default oval.
    fn default() -> Self {
        let oval = OvalSpec::default();
        let line = oval.centreline().expect("the default oval is always valid");
        Self { oval, line }
    }
}

impl Session {
    /// Replaces the oval's settings. On error the session keeps its previous track.
    ///
    /// # Errors
    /// The reason the settings cannot make a track, as text for the UI.
    pub fn set_oval(
        &mut self,
        straight_m: f64,
        radius_m: f64,
        width_m: f64,
        turn_left: bool,
    ) -> Result<(), String> {
        let oval = OvalSpec {
            straight_m,
            radius_m,
            width_m,
            turn: if turn_left { Turn::Left } else { Turn::Right },
            ..self.oval
        };
        self.line = oval.centreline().map_err(describe)?;
        self.oval = oval;
        Ok(())
    }

    /// The straight, radius and width settings, in the order `set_oval` takes them.
    #[must_use]
    pub fn settings(&self) -> [Setting; 3] {
        let setting = |label, value, (min, max)| Setting {
            label,
            value,
            min,
            max,
        };
        [
            setting("Straight length", self.oval.straight_m, STRAIGHT_RANGE_M),
            setting("Turn radius", self.oval.radius_m, RADIUS_RANGE_M),
            setting("Road width", self.oval.width_m, WIDTH_RANGE_M),
        ]
    }

    /// True when the oval turns left.
    #[must_use]
    pub fn turns_left(&self) -> bool {
        self.oval.turn == Turn::Left
    }

    /// Lap length, metres.
    #[must_use]
    pub fn lap_length(&self) -> f64 {
        self.line.length()
    }

    /// Ground-plane points `[x, z]` along one edge of the road, in driving order.
    #[must_use]
    pub fn outline(&self, edge: Edge) -> Vec<[f32; 2]> {
        // The lateral offset is measured from the centre along each frame's side vector.
        self.line
            .frames()
            .iter()
            .map(|f| {
                let lateral = match edge {
                    Edge::Centre => 0.0,
                    Edge::Left => f.half_width_left,
                    Edge::Right => -f.half_width_right,
                };
                let p = f.point_at(lateral);
                [p.x as f32, p.z as f32]
            })
            .collect()
    }

    /// Builds, checks and writes the track to `<out_dir>/<id>/`; returns that folder.
    ///
    /// # Errors
    /// The reason the export failed, as text for the UI.
    pub fn export(&self, out_dir: &Path, id: &str) -> Result<String, String> {
        if out_dir.as_os_str().is_empty() {
            return Err("choose a folder to export into".to_owned());
        }
        let files = build_track_files(&self.line, &ExportSpec::new(id)).map_err(describe)?;
        verify(&files).map_err(describe)?;
        let folder = write_files(out_dir, &files).map_err(describe)?;
        Ok(folder.display().to_string())
    }
}

#[cfg(test)]
mod tests;
