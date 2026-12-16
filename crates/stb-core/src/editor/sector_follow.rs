//! Automatic sector lines follow the start (T-157). "Add automatic sectors" puts two
//! lines at a third and two thirds of the lap from the timing line. While they are still
//! there, an edit that moves the timing line (placing or dragging the start/finish, a
//! separate timing line, the automatic start moving, or a layout edit that changes the
//! lap) moves them with it, in the same undo step. Once the user moves a line, the lines
//! are theirs and stay where they are put.

use super::state::Editor;
use crate::layout::{Station, station_at};
use crate::timing::{AUTOMATIC_SECTOR_FRACTIONS, SECTOR_ID_PREFIX, SectorLine, lap_fraction};

/// A line this close to its automatic place, metres along the lap, still counts as there.
const AUTOMATIC_PLACE_TOLERANCE_M: f64 = 0.5;

impl Editor {
    /// Where the automatic sector lines go on the current layout: a station at each
    /// automatic share of the lap, counted from the timing line. `None` only for a
    /// layout with no elements.
    #[must_use]
    pub fn automatic_sector_stations(&self) -> Option<Vec<Station>> {
        let origin_s = self.timing_origin_s();
        let lap_m = self.layout().length_m;
        AUTOMATIC_SECTOR_FRACTIONS
            .iter()
            .map(|f| {
                let s = (origin_s + f * lap_m).rem_euclid(lap_m);
                station_at(s, self.document().ids(), self.layout())
            })
            .collect()
    }

    /// The automatic sector lines on the current layout, numbered from 1 in lap order as
    /// the editor numbers lines it adds. `None` only for a layout with no elements.
    #[must_use]
    pub fn automatic_sector_lines(&self) -> Option<Vec<SectorLine>> {
        let stations = self.automatic_sector_stations()?;
        Some(
            stations
                .into_iter()
                .enumerate()
                .map(|(i, at)| SectorLine::new(&format!("{SECTOR_ID_PREFIX}{}", i + 1), at))
                .collect(),
        )
    }

    /// Whether the sector lines sit where "Add automatic sectors" puts them: one at each
    /// automatic share of the lap from the timing line, within half a metre.
    #[must_use]
    pub fn sectors_at_automatic_places(&self) -> bool {
        let lap_m = self.layout().length_m;
        let lines = self.document().sector_lines().unwrap_or_default();
        if lines.len() != AUTOMATIC_SECTOR_FRACTIONS.len() || lap_m <= 0.0 {
            return false;
        }
        // Each line's share of the lap from the timing line, in lap order.
        let origin_s = self.timing_origin_s();
        let mut shares: Vec<f64> = self
            .sector_line_places()
            .into_iter()
            .map(|(_, s)| lap_fraction(s, origin_s, lap_m))
            .collect();
        shares.sort_by(f64::total_cmp);
        shares.len() == AUTOMATIC_SECTOR_FRACTIONS.len()
            && shares
                .iter()
                .zip(AUTOMATIC_SECTOR_FRACTIONS)
                .all(|(share, want)| ((share - want) * lap_m).abs() <= AUTOMATIC_PLACE_TOLERANCE_M)
    }

    /// The sector lines as they stand before an edit, when they are at their automatic
    /// places and so should follow the timing line through it; `None` otherwise.
    pub(super) fn sectors_to_follow(&self) -> Option<Vec<SectorLine>> {
        self.sectors_at_automatic_places()
            .then(|| self.document().sector_lines().map(<[SectorLine]>::to_vec))
            .flatten()
    }

    /// After an edit: when the lines were at their automatic places (`before`, from
    /// [`Self::sectors_to_follow`]) and the edit left them alone, puts them back at the
    /// automatic places from the timing line, keeping their ids in lap order. Part of
    /// the edit's undo step, so it records nothing itself.
    pub(super) fn follow_timing_line(&mut self, before: Option<Vec<SectorLine>>) {
        // Lines the edit itself changed (added, moved, removed, replaced) are the user's.
        let Some(before) = before else { return };
        if self.document().sector_lines() != Some(before.as_slice())
            || self.sectors_at_automatic_places()
        {
            return;
        }
        let Some(stations) = self.automatic_sector_stations() else {
            return;
        };
        // Keep the ids in lap order, so "Sector line 1" stays the first one round the lap.
        let origin_s = self.timing_origin_s();
        let lap_m = self.layout().length_m;
        let mut places = self.sector_line_places();
        places.sort_by(|a, b| {
            lap_fraction(a.1, origin_s, lap_m).total_cmp(&lap_fraction(b.1, origin_s, lap_m))
        });
        let lines = places
            .into_iter()
            .zip(stations)
            .map(|((id, _), at)| SectorLine::new(&id, at))
            .collect();
        // The lines sit on this layout's own elements, so this never refuses them.
        let _ = self.doc.set_sector_lines(Some(lines));
    }
}

#[cfg(test)]
mod tests;
