//! The editor's sector line edits (T-024): each one an undo step, with a drag of one
//! line merged into a single step. Like kerb edits they never change the layout, so
//! they skip the layout and racing line rebuild. Also where the lines go in an
//! export: their shares of the exported lap, measured from its start line.

use super::document::EditError;
use super::elevation::lap_s;
use super::state::Editor;
use crate::export::ExportSpec;
use crate::layout::{Station, station_at};
use crate::timing::{AUTOMATIC_SECTOR_FRACTIONS, SECTOR_ID_PREFIX, SectorLine, lap_fraction};
use crate::track::Centreline;

/// Merge key prefix for moves of one sector line.
const MOVE_KEY: &str = "sector-move";

impl Editor {
    /// Each sector line the user placed, as its id and its plan distance along the
    /// current layout (wrapped onto one lap on a circuit), in the order they were
    /// added. Empty when the track is timed automatically.
    #[must_use]
    pub fn sector_line_places(&self) -> Vec<(String, f64)> {
        // Lines always sit on this track's elements, so none is skipped in practice.
        let doc = self.document();
        doc.sector_lines()
            .unwrap_or_default()
            .iter()
            .filter_map(|l| Some((l.id.clone(), lap_s(&l.at, doc.ids(), self.layout())?)))
            .collect()
    }

    /// Each sector line's share of the lap from the timing line at plan distance
    /// `origin_s` (T-138: the start/finish line unless the track has a separate timing
    /// line), or the automatic thirds when the user has placed none.
    #[must_use]
    pub fn sector_fractions(&self, origin_s: f64) -> Vec<f64> {
        // Automatic timing is a fixed split of whatever lap is exported.
        if self.document().sector_lines().is_none() {
            return AUTOMATIC_SECTOR_FRACTIONS.to_vec();
        }
        let lap_m = self.layout().length_m;
        self.sector_line_places()
            .into_iter()
            .map(|(_, s)| lap_fraction(s, origin_s, lap_m))
            .collect()
    }

    /// Adds a sector line at `at`; returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_sector_line`].
    pub fn add_sector_line(&mut self, at: Station, now_ms: u64) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, _| d.add_sector_line(at))
    }

    /// Moves sector line `id` to `to`. One drag of that line is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_sector_line`].
    pub fn move_sector_line(
        &mut self,
        id: &str,
        to: Station,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{MOVE_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.move_sector_line(id, to))
    }

    /// Removes sector line `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_sector_line`].
    pub fn remove_sector_line(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_sector_line(id))
    }

    /// Drops the user's sector lines and goes back to automatic timing (thirds of the
    /// lap). One undo step; nothing is recorded when the track is already automatic.
    ///
    /// # Errors
    /// Never in practice; the signature matches the other edits.
    pub fn use_automatic_sectors(&mut self, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_sector_lines(None))
    }

    /// Places the automatic sectors as real, editable lines: one at a third and one at
    /// two thirds of the lap from the timing line (T-137), replacing any lines there
    /// are. One undo step.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a layout with no elements to put them on.
    pub fn add_automatic_sectors(&mut self, now_ms: u64) -> Result<(), EditError> {
        // Where each third falls on the layout, counted from the timing line.
        let origin_s = self.timing_origin_s();
        let lap_m = self.layout().length_m;
        let stations: Option<Vec<Station>> = AUTOMATIC_SECTOR_FRACTIONS
            .iter()
            .map(|f| {
                let s = (origin_s + f * lap_m).rem_euclid(lap_m);
                station_at(s, self.document().ids(), self.layout())
            })
            .collect();
        // An editor always keeps elements, so this only guards the type.
        let Some(stations) = stations else {
            return Err(EditError::BadField("the track has no elements".to_owned()));
        };
        // Number them from 1 in lap order, as the editor numbers lines it adds.
        let lines = stations
            .into_iter()
            .enumerate()
            .map(|(i, at)| SectorLine::new(&format!("{SECTOR_ID_PREFIX}{}", i + 1), at))
            .collect();
        self.apply_surface(None, now_ms, |d, _| d.set_sector_lines(Some(lines)))
    }

    /// `spec` with the sector lines' shares of `road` (the exported lap), whose start
    /// line may not be the layout's start.
    pub(super) fn with_timing(&self, mut spec: ExportSpec, road: &Centreline) -> ExportSpec {
        // The export's lap starts at its start line; find where that is on the layout.
        let start = road.frames()[0].position;
        let (start_s, _) = self.layout().position_of(start.x, -start.z, None);
        // Gate 0 is the separate timing line if there is one, else the start line; the
        // sectors count from it. The scene takes the timing line as a share of the lap.
        let origin_s = self.timing_line_s().unwrap_or(start_s);
        spec.scene.sector_fractions = self.sector_fractions(origin_s);
        spec.scene.timing_start = lap_fraction(origin_s, start_s, self.layout().length_m);
        spec
    }
}

#[cfg(test)]
mod tests;
