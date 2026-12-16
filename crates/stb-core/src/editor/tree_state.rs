//! The editor's tree band edits (T-043): each one an undo step, with a drag of one
//! band's end or one rule merged into a single step. Trees never change the layout,
//! so like wall edits they skip the layout and racing line rebuild.

use super::document::EditError;
use super::state::Editor;
use super::trees::{BandEnd, TreeRule};
use crate::pit::Side;
use crate::scenery::{TreeBand, TreeError, TreeSpecies, band_span};
use crate::wall::WallSpan;

/// Merge key prefix for moves of one band end.
const END_KEY: &str = "tree-end";
/// Merge key prefix for changes to one rule of one band.
const RULE_KEY: &str = "tree-rule";
/// Merge key prefix for changes to one species' weight in one band.
const WEIGHT_KEY: &str = "tree-weight";

impl Editor {
    /// Every tree band with the stretch it covers on the current layout, or why it
    /// does not fit.
    #[must_use]
    pub fn tree_band_spans(&self) -> Vec<(&TreeBand, Result<WallSpan, TreeError>)> {
        let doc = self.document();
        doc.tree_bands()
            .iter()
            .map(|b| (b, band_span(b, doc.ids(), self.layout())))
            .collect()
    }

    /// Adds a tree band on `side` between centreline distances `from_s` and `to_s`,
    /// its near edge `from_road_m` from the road edge; returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_tree_band`].
    pub fn add_tree_band(
        &mut self,
        side: Side,
        (from_s, to_s): (f64, f64),
        from_road_m: f64,
        now_ms: u64,
    ) -> Result<String, EditError> {
        let ends = (self.station_at_s(from_s)?, self.station_at_s(to_s)?);
        self.apply_surface(None, now_ms, |d, layout| {
            d.add_tree_band(side, ends, from_road_m, layout)
        })
    }

    /// Sets `rule` of band `id` to `value`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_tree_rule`].
    pub fn set_tree_rule(
        &mut self,
        id: &str,
        rule: TreeRule,
        value: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{RULE_KEY}:{id}:{}", rule.name());
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.set_tree_rule(id, rule, value, layout)
        })
    }

    /// Sets the weight of `species` in band `id`'s mix. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_tree_weight`].
    pub fn set_tree_weight(
        &mut self,
        id: &str,
        species: TreeSpecies,
        weight: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{WEIGHT_KEY}:{id}:{}", species.name());
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.set_tree_weight(id, species, weight, layout)
        })
    }

    /// Moves band `id` to `side` of the road.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_tree_side(&mut self, id: &str, side: Side, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.edit_tree_band(id, layout, |b| b.side = side)
        })
    }

    /// Sets band `id`'s seed, which gives it a new set of trees.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a seed out of range.
    pub fn set_tree_seed(&mut self, id: &str, seed: u32, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.edit_tree_band(id, layout, |b| b.seed = seed)
        })
    }

    /// Moves `end` of band `id` to centreline distance `s`. One drag is one undo step.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, or a band that would be too short
    /// or backwards.
    pub fn move_tree_band_end(
        &mut self,
        id: &str,
        end: BandEnd,
        s: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let at = self.station_at_s(s)?;
        let key = format!("{END_KEY}:{id}:{end:?}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.edit_tree_band(id, layout, |b| match end {
                BandEnd::Start => b.start = at,
                BandEnd::End => b.end = at,
            })
        })
    }

    /// Removes tree band `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_tree_band`].
    pub fn remove_tree_band(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_tree_band(id))
    }
}

#[cfg(test)]
mod tests;
