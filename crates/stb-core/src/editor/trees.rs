//! Tree bands in the document (T-043): their save field, what happens to them when
//! elements are removed or the track is reversed, and the edits the editor offers
//! (add, change side, any rule, the species mix and the seed, move either end, remove).
//!
//! Every edit checks its arguments first, so a refused edit changes nothing. A band
//! never folds or blocks anything, so unlike a wall it only has to stay on the track.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::layout::{Layout, Station};
use crate::pit::Side;
use crate::scenery::{
    MAX_CLEAR_M, MAX_DENSITY_PER_HA, MAX_DEPTH_M, MAX_FROM_ROAD_M, MAX_HEIGHT_SCALE,
    MAX_MIN_SPACING_M, MAX_TREE_BANDS, MIN_DENSITY_PER_HA, MIN_DEPTH_M, MIN_HEIGHT_SCALE,
    MIN_MIN_SPACING_M, ROAD_CLEAR_M, TREE_BAND_ID_PREFIX, TreeBand, TreeSpecies, band_span,
};

/// Save field holding the tree bands. The web app keeps it as an unknown field.
pub const TREE_BANDS_FIELD: &str = "treeBands";

/// One of a tree band's two ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandEnd {
    /// Where it starts.
    Start,
    /// Where it ends.
    End,
}

/// A tree band's rule the inspector sets with a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeRule {
    /// Gap from the road edge to the band's near edge, metres.
    FromRoad,
    /// How deep the band reaches, metres.
    Depth,
    /// Trees per hectare.
    Density,
    /// Least distance between trees, metres.
    Spacing,
    /// Least gap from the road for a tree with no wall in front, metres.
    Clear,
    /// The species' heights times this.
    HeightScale,
}

impl TreeRule {
    /// Every rule, in the order the inspector shows them.
    pub const ALL: [Self; 6] = [
        Self::FromRoad,
        Self::Depth,
        Self::Density,
        Self::Spacing,
        Self::Clear,
        Self::HeightScale,
    ];

    /// The name the editor passes around (the band's save field).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::FromRoad => "fromRoadM",
            Self::Depth => "depthM",
            Self::Density => "densityPerHa",
            Self::Spacing => "minSpacingM",
            Self::Clear => "clearM",
            Self::HeightScale => "heightScale",
        }
    }

    /// The rule named `name`, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.name() == name)
    }

    /// The least and most the rule may be, for the inspector's controls (NFR-18);
    /// [`TreeBand::check`] holds a band to the same limits.
    #[must_use]
    pub fn range(self) -> (f64, f64) {
        match self {
            Self::FromRoad => (0.0, MAX_FROM_ROAD_M),
            Self::Depth => (MIN_DEPTH_M, MAX_DEPTH_M),
            Self::Density => (MIN_DENSITY_PER_HA, MAX_DENSITY_PER_HA),
            Self::Spacing => (MIN_MIN_SPACING_M, MAX_MIN_SPACING_M),
            Self::Clear => (ROAD_CLEAR_M, MAX_CLEAR_M),
            Self::HeightScale => (MIN_HEIGHT_SCALE, MAX_HEIGHT_SCALE),
        }
    }

    /// The rule's value on `band`.
    #[must_use]
    pub fn get(self, band: &TreeBand) -> f64 {
        match self {
            Self::FromRoad => band.from_road_m,
            Self::Depth => band.depth_m,
            Self::Density => band.density_per_ha,
            Self::Spacing => band.min_spacing_m,
            Self::Clear => band.clear_m,
            Self::HeightScale => band.height_scale,
        }
    }

    /// Sets the rule's value on `band`.
    pub fn set(self, band: &mut TreeBand, value: f64) {
        let field = match self {
            Self::FromRoad => &mut band.from_road_m,
            Self::Depth => &mut band.depth_m,
            Self::Density => &mut band.density_per_ha,
            Self::Spacing => &mut band.min_spacing_m,
            Self::Clear => &mut band.clear_m,
            Self::HeightScale => &mut band.height_scale,
        };
        *field = value;
    }
}

/// Takes the tree bands out of a save's extra fields when they read and fit `ids`
/// (see [`fits`]). Otherwise the field stays in the extras untouched, so saving
/// writes it back as read.
pub(super) fn take_tree_bands(extras: &mut Map<String, Value>, ids: &[String]) -> Vec<TreeBand> {
    // Read the field; any problem leaves it as an extra.
    let Some(value) = extras.get(TREE_BANDS_FIELD) else {
        return Vec::new();
    };
    let Ok(bands) = serde_json::from_value::<Vec<TreeBand>>(value.clone()) else {
        return Vec::new();
    };
    if !fits(&bands, ids) {
        return Vec::new();
    }
    extras.remove(TREE_BANDS_FIELD);
    bands
}

/// Whether `bands` can belong to a document whose element ids are `ids`: at most
/// [`MAX_TREE_BANDS`], each id once, good values, and every station on one of `ids`.
fn fits(bands: &[TreeBand], ids: &[String]) -> bool {
    let mut seen: Vec<&str> = bands.iter().map(|b| b.id.as_str()).collect();
    seen.sort_unstable();
    seen.dedup();
    bands.len() <= MAX_TREE_BANDS
        && seen.len() == bands.len()
        && bands.iter().all(|b| b.check().is_ok())
        && bands
            .iter()
            .flat_map(TreeBand::stations)
            .all(|s| ids.contains(&s.element))
}

/// The error for an id that names no tree band.
fn no_band(id: &str) -> EditError {
    EditError::BadField(format!("there is no tree band {id}"))
}

impl Document {
    /// The tree bands, in the order they were added.
    #[must_use]
    pub fn tree_bands(&self) -> &[TreeBand] {
        &self.trees
    }

    /// Writes the tree bands into a save, when there are any.
    pub(super) fn write_tree_bands(&self, save: &mut Map<String, Value>) {
        // Leave the field out entirely when there are none, as for the walls.
        if !self.trees.is_empty() {
            save.insert(TREE_BANDS_FIELD.to_owned(), json!(self.trees));
        }
    }

    /// Drops every tree band with an end on the element at `index`, which is being
    /// removed. Undo brings them back with the element.
    pub(super) fn drop_tree_bands_on(&mut self, index: usize) {
        let gone = &self.ids[index];
        self.trees
            .retain(|b| b.stations().all(|s| &s.element != gone));
    }

    /// After the elements were reversed: each band stays where it is on the ground.
    pub(super) fn reverse_tree_bands(&mut self) {
        for band in &mut self.trees {
            *band = band.reversed();
        }
    }

    /// Every tree band station, to move with its element when one is split.
    pub(super) fn tree_band_stations(&mut self) -> impl Iterator<Item = &mut Station> {
        self.trees
            .iter_mut()
            .flat_map(|b| [&mut b.start, &mut b.end])
    }

    /// A fresh band id: one past the largest `t<number>` in use.
    fn next_tree_band_id(&self) -> String {
        let used = self
            .trees
            .iter()
            .filter_map(|b| b.id.strip_prefix(TREE_BAND_ID_PREFIX)?.parse::<u64>().ok());
        format!("{TREE_BAND_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// Adds a tree band with the default rules on `side` from `start` to `end`, its
    /// near edge `from_road_m` from the road edge; returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] at the band limit, or when the band does not fit `layout`.
    pub fn add_tree_band(
        &mut self,
        side: Side,
        (start, end): (Station, Station),
        from_road_m: f64,
        layout: &Layout,
    ) -> Result<String, EditError> {
        if self.trees.len() >= MAX_TREE_BANDS {
            return Err(EditError::BadField(format!(
                "a track can have at most {MAX_TREE_BANDS} tree bands"
            )));
        }
        let mut band = TreeBand::new(&self.next_tree_band_id(), side, start, end);
        band.from_road_m = from_road_m;
        band_span(&band, &self.ids, layout).map_err(|e| EditError::BadField(e.to_string()))?;
        let id = band.id.clone();
        self.trees.push(band);
        Ok(id)
    }

    /// Runs `change` on a copy of band `id` and keeps it if it still fits `layout`
    /// (or, when it did not fit before, if its values still check).
    pub(super) fn edit_tree_band(
        &mut self,
        id: &str,
        layout: &Layout,
        change: impl FnOnce(&mut TreeBand),
    ) -> Result<(), EditError> {
        let index = self
            .trees
            .iter()
            .position(|b| b.id == id)
            .ok_or_else(|| no_band(id))?;
        let fitted = band_span(&self.trees[index], &self.ids, layout).is_ok();
        let mut band = self.trees[index].clone();
        change(&mut band);
        // A band that fitted must still fit; one that did not only needs good values.
        let result = if fitted {
            band_span(&band, &self.ids, layout).map(|_| ())
        } else {
            band.check()
        };
        result.map_err(|e| EditError::BadField(e.to_string()))?;
        self.trees[index] = band;
        Ok(())
    }

    /// Sets `rule` of band `id` to `value`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a value out of range.
    pub fn set_tree_rule(
        &mut self,
        id: &str,
        rule: TreeRule,
        value: f64,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_tree_band(id, layout, |b| rule.set(b, value))
    }

    /// Sets the weight of `species` in band `id`'s mix.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, a negative weight, or a mix left
    /// with no weight at all.
    pub fn set_tree_weight(
        &mut self,
        id: &str,
        species: TreeSpecies,
        weight: f64,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_tree_band(id, layout, |b| b.mix.set_weight(species, weight))
    }

    /// Removes tree band `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_tree_band(&mut self, id: &str) -> Result<(), EditError> {
        let before = self.trees.len();
        self.trees.retain(|b| b.id != id);
        if self.trees.len() == before {
            return Err(no_band(id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
