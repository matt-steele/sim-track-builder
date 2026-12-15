//! Default drivable areas in the document (T-133): "Place default areas" replaces every
//! area with a gravel trap and, over its inner part, an asphalt run-off beside the
//! outside of every corner, the way "Place default kerbs" does for kerbs. They are
//! ordinary areas (see [`crate::ground::default_stretches`] for where), so every area
//! edit, save and export works on them, and the whole change is one undo step.

use super::document::{Document, EditError};
use super::state::Editor;
use crate::ground::{
    DEFAULT_LAYERS, DEFAULT_WIDTH_SHARES, MAX_AREAS, SurfaceKind, default_stretches,
};
use crate::layout::{Layout, Station, station_at};
use crate::pit::Side;

/// The reason shown when the layout has no corner to put areas beside.
const NO_CORNERS: &str = "there are no corners to put drivable areas beside";
/// The start of the reason shown when corners exist but no area builds beside them.
const NONE_FIT: &str = "no default drivable area fits beside the corners";

impl Document {
    /// Replaces every area with the defaults for the current corners: a gravel trap and
    /// an asphalt run-off over its inner part on the outside of each, in driving order.
    /// A corner whose areas do not build (too tight an outside) is skipped, and corners
    /// past the most areas a track may have are left out. Returns how many areas it made.
    ///
    /// # Errors
    /// [`EditError::BadField`] when no corner takes an area; nothing then changes.
    pub fn place_default_areas(&mut self, layout: &Layout) -> Result<usize, EditError> {
        // Step 1: set the old areas aside so a failure can put them back.
        let before = std::mem::take(&mut self.runoff);
        let ids = self.ids().to_vec();
        let stretches = default_stretches(layout);
        // The first reason an area was refused, to tell the user why none was placed.
        let mut first_refusal: Option<EditError> = None;
        // Step 2: each corner's stretch gets every layer, bottom of the stack first.
        for stretch in &stretches {
            let (Some(start), Some(end)) = (
                station_at(stretch.from_s, &ids, layout),
                station_at(stretch.to_s, &ids, layout),
            ) else {
                continue;
            };
            // A corner is all or nothing, so no corner is left with half its layers.
            if self.runoff.len() + DEFAULT_LAYERS.len() > MAX_AREAS {
                break;
            }
            let placed = self.runoff.len();
            let result = DEFAULT_LAYERS.iter().try_for_each(|&(surface, width_m)| {
                self.add_default_layer(surface, stretch.side, (&start, &end), width_m, layout)
            });
            if let Err(refusal) = result {
                first_refusal.get_or_insert(refusal);
                self.runoff.truncate(placed);
            }
        }
        // Step 3: keep the new areas, or put the old ones back when there are none.
        if self.runoff.is_empty() {
            self.runoff = before;
            let reason = match first_refusal {
                Some(refusal) => format!("{NONE_FIT} ({refusal})"),
                None => NO_CORNERS.to_owned(),
            };
            return Err(EditError::BadField(reason));
        }
        Ok(self.runoff.len())
    }

    /// Adds one default layer, `width_m` out, trying narrower widths
    /// ([`DEFAULT_WIDTH_SHARES`]) when the full one does not build.
    ///
    /// # Errors
    /// The refusal of the narrowest width, when none builds.
    fn add_default_layer(
        &mut self,
        surface: SurfaceKind,
        side: Side,
        (start, end): (&Station, &Station),
        width_m: f64,
        layout: &Layout,
    ) -> Result<(), EditError> {
        let mut last = None;
        for share in DEFAULT_WIDTH_SHARES {
            let anchors = (start.clone(), end.clone());
            match self.add_runoff_band(surface, side, anchors, width_m * share, layout) {
                Ok(_) => return Ok(()),
                Err(refusal) => last = Some(refusal),
            }
        }
        Err(last.unwrap_or_else(|| EditError::BadField(NONE_FIT.to_owned())))
    }
}

impl Editor {
    /// Replaces every area with the defaults at the corners; one undo step. Returns how
    /// many areas it made.
    ///
    /// # Errors
    /// See [`Document::place_default_areas`].
    pub fn place_default_areas(&mut self, now_ms: u64) -> Result<usize, EditError> {
        self.apply_surface(None, now_ms, Document::place_default_areas)
    }
}

#[cfg(test)]
mod tests;
