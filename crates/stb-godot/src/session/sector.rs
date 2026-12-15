//! Sector lines as the UI sees and edits them (T-024): each line across the road on
//! the map, whether the track is timed automatically, picking a line under the
//! pointer, and the edits (add where clicked, drag along the road, remove, back to
//! automatic), each an undo step with a drag merged into one.

use stb_core::ground::locate;
use stb_core::layout::{Layout, Station, offset_point, station_at};
use stb_core::pit::Side;
use stb_core::scene::GATE_MARGIN_M;
use stb_core::timing::{MAX_SECTOR_LINES, MIN_GATE_GAP_M};

use super::line::{to_map, to_plan};
use super::{Session, describe_error};

/// One sector line for the map and the Timing card.
#[derive(Debug, Clone, PartialEq)]
pub struct SectorView {
    /// The line's id.
    pub id: String,
    /// 1-based number along the layout from its first element, for labels.
    pub number: usize,
    /// Plan distance along the layout, metres.
    pub s: f64,
    /// Distance past the timing line (the start/finish line unless the track has a
    /// separate one), metres round the lap; lines are numbered by it (T-138).
    pub from_timing_m: f64,
    /// Map position of its left end, where the left gate marker stands.
    pub left: [f32; 2],
    /// Map position of its right end, where the right gate marker stands.
    pub right: [f32; 2],
}

/// The line across the road at `s` on `layout`, gate marker to gate marker, as map points.
pub(super) fn ends(layout: &Layout, s: f64) -> ([f32; 2], [f32; 2]) {
    // The gates stand a margin outside each edge, as the export places them.
    let sample = layout.track_at(s);
    let reach = sample.half_width + GATE_MARGIN_M;
    let (lx, ly) = offset_point(&sample.pose, reach);
    let (rx, ry) = offset_point(&sample.pose, -reach);
    (to_map(lx, ly), to_map(rx, ry))
}

/// The message for a station asked of a layout with no elements (never the case in an
/// editor, which keeps at least two).
fn no_elements() -> String {
    "the track has no elements".to_owned()
}

impl Session {
    /// The most sector lines a track may have (AC reads two).
    #[must_use]
    pub fn max_sector_lines() -> usize {
        MAX_SECTOR_LINES
    }

    /// The shortest sector allowed, metres: how close lines may come to each other
    /// and to the start line.
    #[must_use]
    pub fn min_sector_gap_m() -> f64 {
        MIN_GATE_GAP_M
    }

    /// Whether the track is timed automatically (no sector lines placed by the user).
    #[must_use]
    pub fn sectors_automatic(&self) -> bool {
        self.editor.document().sector_lines().is_none()
    }

    /// Every sector line the user placed, numbered along the layout.
    #[must_use]
    pub fn sector_views(&self) -> Vec<SectorView> {
        // Sort by distance past the timing line so the numbers read in driving order from
        // the start/finish, as AC numbers its gates.
        let layout = self.editor.layout();
        let mut places: Vec<(String, f64, f64)> = self
            .editor
            .sector_line_places()
            .into_iter()
            .map(|(id, s)| (id, s, self.editor.distance_from_timing(s)))
            .collect();
        places.sort_by(|a, b| a.2.total_cmp(&b.2));
        places
            .into_iter()
            .enumerate()
            .map(|(i, (id, s, from_timing_m))| {
                let (left, right) = ends(layout, s);
                SectorView {
                    id,
                    number: i + 1,
                    s,
                    from_timing_m,
                    left,
                    right,
                }
            })
            .collect()
    }

    /// The id of the sector line within `reach_m` along the road of map position `at`,
    /// where `at` is on the road or within `reach_m` of its gates; the nearest wins.
    #[must_use]
    pub fn sector_at(&self, at: [f64; 2], reach_m: f64) -> Option<String> {
        // Measure the point along and across the track once.
        let layout = self.editor.layout();
        let (x, y) = to_plan(at);
        let (s, offset) = layout.position_of(x, y, None);
        let across = layout.track_at(s).half_width + GATE_MARGIN_M + reach_m;
        if offset.abs() > across {
            return None;
        }
        // Distance along the lap, the short way round on a circuit.
        let along = |line_s: f64| {
            let d = (line_s - s).abs();
            if layout.closed {
                d.min(layout.length_m - d)
            } else {
                d
            }
        };
        self.editor
            .sector_line_places()
            .into_iter()
            .map(|(id, line_s)| (id, along(line_s)))
            .filter(|(_, d)| *d <= reach_m)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// The station on the road nearest map position `at`, searching near `near` if given.
    fn sector_station(&self, at: [f64; 2], near: Option<f64>) -> Result<Station, String> {
        // Either edge gives the same distance along; only the distance is used.
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let place = locate(layout, Side::Left, to_plan(at), near);
        station_at(place.s, doc.ids(), layout).ok_or_else(no_elements)
    }

    /// Adds a sector line across the road at the place nearest map position `at`;
    /// returns its id.
    ///
    /// # Errors
    /// A refused edit (already two lines), as text.
    pub fn add_sector_line_at(&mut self, at: [f64; 2]) -> Result<String, String> {
        let station = self.sector_station(at, None)?;
        let now = self.now();
        self.editor
            .add_sector_line(station, now)
            .map_err(describe_error)
    }

    /// Drags sector line `id` to the place on the road nearest map position `at`,
    /// searching near where it is now. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn move_sector_line(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        // Search near the line's current place, so a drag never jumps across the infield.
        let near = self
            .editor
            .sector_line_places()
            .into_iter()
            .find(|(line, _)| line == id)
            .map(|(_, s)| s)
            .ok_or_else(|| format!("there is no sector line `{id}`"))?;
        let station = self.sector_station(at, Some(near))?;
        let now = self.now();
        self.editor
            .move_sector_line(id, station, now)
            .map_err(describe_error)
    }

    /// Removes sector line `id`.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn remove_sector_line(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_sector_line(id, now)
            .map_err(describe_error)
    }

    /// Places the automatic sectors as two real lines, a third and two thirds of the lap
    /// from the timing line, replacing any lines there are (T-137).
    ///
    /// # Errors
    /// The reason, as text, for a layout with nothing to put them on.
    pub fn add_automatic_sectors(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor
            .add_automatic_sectors(now)
            .map_err(describe_error)
    }

    /// Drops the user's sector lines and times the lap automatically again.
    ///
    /// # Errors
    /// Never in practice; kept as text like the other edits.
    pub fn use_automatic_sectors(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor
            .use_automatic_sectors(now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
