//! Edge trims in the session: where each trim point stands on the map, picking one
//! under the pointer, adding one by clicking beside the road, dragging one (along the
//! road and in or out from the edge) and removing one. Map coordinates are metres,
//! x east and y south.

use stb_core::layout::{offset_point, station_s};
use stb_core::pit::Side;
use stb_core::trim::{EdgeTrim, MAX_TRIM_M};

use super::wall::segment_distance;
use super::wall_edit::DRAG_REACH_M;
use super::{Session, describe_error};

/// One trim point as the map shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeTrimView {
    /// Its index, which names it in every edit.
    pub index: usize,
    /// `left` or `right`.
    pub side: &'static str,
    /// Metres the edge moves out (positive) or in (negative) there.
    pub trim_m: f64,
    /// Where the point stands on the trimmed edge, map metres.
    pub at: [f32; 2],
}

/// The save name of `side`.
fn side_label(side: Side) -> &'static str {
    match side {
        Side::Left => "left",
        Side::Right => "right",
    }
}

impl Session {
    /// The map position of `trim`'s point on its edge, or `None` when its element is gone.
    fn edge_trim_position(&self, trim: &EdgeTrim) -> Option<[f32; 2]> {
        let layout = self.editor.layout();
        let s = station_s(&trim.station, self.editor.document().ids(), layout)?;
        let sample = layout.track_at(s);
        let out = sample.half_width + trim.trim_m;
        let (x, y) = offset_point(&sample.pose, trim.side.sign() * out);
        Some([x as f32, -y as f32])
    }

    /// Every edge trim point, in the order added.
    #[must_use]
    pub fn edge_trims(&self) -> Vec<EdgeTrimView> {
        self.editor
            .edge_trims()
            .iter()
            .enumerate()
            .filter_map(|(index, t)| {
                Some(EdgeTrimView {
                    index,
                    side: side_label(t.side),
                    trim_m: t.trim_m,
                    at: self.edge_trim_position(t)?,
                })
            })
            .collect()
    }

    /// The index of the trim point within `radius_m` of map position `at`, the nearest
    /// if several are.
    #[must_use]
    pub fn edge_trim_at(&self, at: [f64; 2], radius_m: f64) -> Option<usize> {
        self.edge_trims()
            .into_iter()
            .map(|v| (segment_distance(at, v.at, v.at), v.index))
            .filter(|(d, _)| *d <= radius_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, index)| index)
    }

    /// Adds a trim point on the edge nearest map position `at`, at the edge as it is
    /// (no trim yet), for dragging; returns its index.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn add_edge_trim_at(&mut self, at: [f64; 2]) -> Result<usize, String> {
        let spot = self.wall_spot(at, None);
        let now = self.now();
        let trim = self.editor.layout().track_at(spot.s).trim_for(spot.side);
        self.editor
            .add_edge_trim(spot.side, (spot.s, trim), now)
            .map_err(describe_error)
    }

    /// Drags trim point `index` to map position `at`: along the road to the spot beside
    /// it, and in or out until its edge passes through `at` (held to the trim limit).
    ///
    /// # Errors
    /// An unknown point or a refused edit, as text.
    pub fn move_edge_trim(&mut self, index: usize, at: [f64; 2]) -> Result<(), String> {
        let trim = self
            .editor
            .edge_trims()
            .get(index)
            .cloned()
            .ok_or_else(|| format!("there is no edge trim point {index}"))?;
        // Step 1: the road beside the pointer, near the point's own stretch.
        // A point whose element is gone cannot be edited, so the station is always found.
        let here = station_s(
            &trim.station,
            self.editor.document().ids(),
            self.editor.layout(),
        )
        .unwrap_or_default();
        let (x, y) = super::line::to_plan(at);
        let layout = self.editor.layout();
        let (s, offset) = layout.position_near(x, y, here, DRAG_REACH_M);
        // Step 2: how far past the untrimmed edge the pointer is, on the point's own side.
        let moved = offset * trim.side.sign() - layout.track_at(s).half_width;
        let now = self.now();
        self.editor
            .place_edge_trim(index, (s, moved.clamp(-MAX_TRIM_M, MAX_TRIM_M)), now)
            .map_err(describe_error)
    }

    /// Removes trim point `index`.
    ///
    /// # Errors
    /// An unknown point, as text.
    pub fn remove_edge_trim(&mut self, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_edge_trim(index, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
