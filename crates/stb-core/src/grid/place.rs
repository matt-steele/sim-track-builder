//! Where each grid slot and pit box goes relative to the start line, from a
//! [`GridShape`]. Distances are along the lap; lateral offsets are metres left of the
//! centreline (negative is right), as everywhere in the core.

use super::design::{GridShape, MAX_STAGGER_SHARE, RowStyle};
use crate::pit::Side;

/// Columns between one dropped-back column and the next: every second column drops back.
const STAGGER_PERIOD: usize = 2;

impl GridShape {
    /// The column grid slot `slot` is in: slots fill each row across, pole first.
    #[must_use]
    pub fn column_of(&self, slot: usize) -> usize {
        slot % self.columns.max(1)
    }

    /// Where grid slot `slot` sits relative to the start line, as `(behind, lateral)` in
    /// metres: how far back along the track, and how far left of the centreline.
    ///
    /// Slot 0 is pole, in the column on the pole side. Each row is `row_gap_m` behind the
    /// one before; staggered, every even-numbered column (the second, then the fourth)
    /// drops back a further `stagger_m` (T-282).
    #[must_use]
    pub fn slot_offset(&self, slot: usize) -> (f64, f64) {
        // Row and column of the slot, counting from pole.
        let columns = self.columns.max(1);
        let (row, column) = (slot / columns, self.column_of(slot));
        let stagger = match self.row_style {
            RowStyle::Staggered => (column % STAGGER_PERIOD) as f64 * self.stagger_m,
            RowStyle::SideBySide => 0.0,
        };
        let behind = self.setback_m + row as f64 * self.row_gap_m + stagger;
        // Columns are spread evenly about the centreline, pole column outermost on its side.
        let from_centre = ((columns - 1) as f64 / 2.0 - column as f64) * self.column_gap_m;
        // A moved slot (T-090): further along means less far behind.
        let nudge = self.slot_nudges.get(slot).copied().unwrap_or_default();
        (
            behind - nudge.along_m,
            self.pole_side.sign() * from_centre + nudge.lateral_m,
        )
    }

    /// The stagger a save from before it was a setting (T-282) drew: the equal share of
    /// the row spacing each column dropped back, which for two columns is the whole
    /// stagger, capped at half the row spacing.
    #[must_use]
    pub fn legacy_stagger_m(&self) -> f64 {
        (self.row_gap_m / self.columns.max(1) as f64).min(self.row_gap_m * MAX_STAGGER_SHARE)
    }

    /// How far behind the start line the back of the first `slots` grid slots sits,
    /// metres. With no slots it is the pole's setback.
    #[must_use]
    pub fn grid_depth(&self, slots: usize) -> f64 {
        (0..slots)
            .map(|slot| self.slot_offset(slot).0)
            .fold(self.setback_m, f64::max)
    }

    /// How far past the start line pit box `index` is, metres.
    #[must_use]
    pub fn pit_ahead(&self, index: usize) -> f64 {
        let nudge = self.box_nudges.get(index).copied().unwrap_or_default();
        self.pit_first_m + index as f64 * self.pit_spacing_m + nudge.along_m
    }

    /// How far past the start line the furthest of `boxes` pit boxes is, metres (the
    /// first box's distance with none).
    #[must_use]
    pub fn pits_reach(&self, boxes: usize) -> f64 {
        (0..boxes.max(1))
            .map(|index| self.pit_ahead(index))
            .fold(f64::MIN, f64::max)
    }

    /// How far past the start line the front of the first `slots` grid slots reaches,
    /// metres: zero unless a slot was moved ahead of the line.
    #[must_use]
    pub fn grid_front(&self, slots: usize) -> f64 {
        (0..slots)
            .map(|slot| -self.slot_offset(slot).0)
            .fold(0.0, f64::max)
    }

    /// How far behind the start line the furthest-back of `boxes` pit boxes is, metres:
    /// zero unless a box was moved behind the line.
    #[must_use]
    pub fn pits_behind(&self, boxes: usize) -> f64 {
        (0..boxes)
            .map(|index| -self.pit_ahead(index))
            .fold(0.0, f64::max)
    }

    /// The lateral offset of a pit box beside a road whose edges are `half_left` and
    /// `half_right` metres from the centreline: outside the edge on the pit side, then
    /// moved by the box's nudge.
    #[must_use]
    pub fn pit_lateral(&self, index: usize, half_left: f64, half_right: f64) -> f64 {
        let edge = match self.pit_side {
            Side::Left => half_left,
            Side::Right => half_right,
        };
        let nudge = self.box_nudges.get(index).copied().unwrap_or_default();
        self.pit_side.sign() * (edge + self.pit_offset_m) + nudge.lateral_m
    }
}

#[cfg(test)]
mod tests;
