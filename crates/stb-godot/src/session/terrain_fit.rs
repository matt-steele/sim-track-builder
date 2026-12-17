//! Fitting the road to the terrain as the UI drives it (T-229, under T-226): the track's
//! default hold and falloff for the land, the Fit to terrain button, and a marker's own
//! hold and falloff.

use stb_core::terrain::SeamShape;
use stb_core::terrain_fit::FitSpec;

use super::{Session, describe_error};

/// What a fit did, for the card's message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FitReport {
    /// Markers the fit made.
    pub created: usize,
    /// Markers of the user's own the fit worked round (kept, or dropped with "replace all").
    pub manual: usize,
}

impl Session {
    /// The track's default hold and falloff, or None while the land uses the plain falloff.
    #[must_use]
    pub fn land_shape(&self) -> Option<SeamShape> {
        self.editor.document().land_shape()
    }

    /// Sets the default hold and falloff, or with None goes back to the plain falloff.
    /// One slider drag is one undo step.
    ///
    /// # Errors
    /// A distance out of range, as text.
    pub fn set_land_shape(&mut self, shape: Option<SeamShape>) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_land_shape(shape, now)
            .map_err(describe_error)
    }

    /// Fits the road to the terrain with `spec` and makes `shape` the land's default hold
    /// and falloff, as one undo step. With `replace_all` the user's own markers go too.
    ///
    /// # Errors
    /// A setting out of range, as text; nothing changes then.
    pub fn fit_to_terrain(
        &mut self,
        spec: &FitSpec,
        shape: SeamShape,
        replace_all: bool,
    ) -> Result<FitReport, String> {
        let now = self.now();
        let done = self
            .editor
            .fit_to_terrain(spec, Some(shape), replace_all, now)
            .map_err(describe_error)?;
        Ok(FitReport {
            created: done.created,
            manual: done.manual,
        })
    }

    /// Sets or clears (None) the hold and falloff of elevation point `id`. One slider
    /// drag is one undo step.
    ///
    /// # Errors
    /// An unknown id or a distance out of range, as text.
    pub fn set_elevation_shape(
        &mut self,
        id: &str,
        hold_m: Option<f64>,
        falloff_m: Option<f64>,
    ) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_elevation_shape(id, hold_m, falloff_m, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
