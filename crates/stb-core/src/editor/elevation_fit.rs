//! Fitting the road to the ground under it, in the document (T-227): samples the natural
//! ground along the centreline and replaces the automatic elevation points with the ones
//! [`crate::terrain_fit`] chooses. Points the user placed or edited are kept as they are.

use super::document::{Document, EditError};
use super::elevation::{ElevationPoint, lap_s};
use super::elevation_edit::MIN_POINT_GAP_M;
use super::state::Editor;
use crate::ground::Landform;
use crate::layout::{Layout, station_at};
use crate::surface::{CurveError, RoadSurface};
use crate::terrain::SeamShape;
use crate::terrain_fit::{
    FitError, FitMarker, FitSpec, GroundProfile, REPORT_GRADE, SteepStretch, fit_profile,
    steep_stretches,
};

/// Merge key for fits, so a fit is one undo step.
const FIT_KEY: &str = "terrain-fit";

impl From<CurveError> for EditError {
    /// A layout too degenerate for an elevation curve says why, as a bad field.
    fn from(error: CurveError) -> Self {
        Self::BadField(error.to_string())
    }
}

impl From<FitError> for EditError {
    /// A refused fit says why, as a bad field.
    fn from(error: FitError) -> Self {
        Self::BadField(error.to_string())
    }
}

/// What a fit did.
#[derive(Debug, Clone, PartialEq)]
pub struct FitOutcome {
    /// Automatic points made.
    pub created: usize,
    /// Points the user had placed that the fit kept (or, with `replace_all`, dropped).
    pub manual: usize,
    /// Where the fitted road is steeper than the validator's grade warning (T-230): the
    /// fit does not flatten the road to hide them.
    pub steep: Vec<SteepStretch>,
}

/// The distance between lap positions `a` and `b`, the short way round on a circuit.
fn lap_gap(a: f64, b: f64, layout: &Layout) -> f64 {
    let d = (a - b).abs();
    if layout.closed {
        d.min(layout.length_m - d)
    } else {
        d
    }
}

impl Document {
    /// The natural ground at every sample of the lap: `count` heights evenly spaced.
    fn ground_along(&self, layout: &Layout, count: usize, spacing_m: f64) -> Vec<f64> {
        let land = Landform::with_curves(self.terrain_points(), self.terrain_curves())
            .with_relief(self.relief())
            .with_imported(self.imported_ground());
        (0..count)
            .map(|i| {
                let pose = layout.track_at(i as f64 * spacing_m).pose;
                land.height_at((pose.x, pose.y))
            })
            .collect()
    }

    /// The elevation points `keep` says to keep, as fixed markers for the fit.
    fn pinned_markers(
        &self,
        layout: &Layout,
        keep: impl Fn(&ElevationPoint) -> bool,
    ) -> Vec<FitMarker> {
        self.elevation
            .iter()
            .filter(|p| keep(p))
            .filter_map(|p| {
                lap_s(&p.at, &self.ids, layout).map(|s| FitMarker {
                    s,
                    height_m: p.height_m(),
                })
            })
            .collect()
    }

    /// Replaces the automatic elevation points with ones that make the road's centre
    /// follow the natural ground within `spec`'s band (T-227). Points the user placed
    /// or edited stay and the fit works round them, unless `replace_all` removes those
    /// too. `shape` sets the track's default hold and falloff for the land (T-228); with
    /// `None` an existing default stays, or the standard one is switched on. Returns what
    /// was done.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a bad setting or a layout whose ground cannot be read.
    pub fn fit_to_terrain(
        &mut self,
        spec: &FitSpec,
        shape: Option<SeamShape>,
        replace_all: bool,
        layout: &Layout,
    ) -> Result<FitOutcome, EditError> {
        spec.check()?;
        // The land now follows the fitted road with the default hold and falloff.
        if let Some(shape) = shape {
            self.set_land_shape(Some(shape))?;
        }
        self.land_shape.get_or_insert_with(SeamShape::default);
        // Sample the ground: a circuit's samples tile the lap, a section's span it.
        let gaps = (layout.length_m / spec.step_m).ceil().max(1.0) as usize;
        let count = if layout.closed { gaps } else { gaps + 1 };
        let spacing = layout.length_m / gaps as f64;
        let heights = self.ground_along(layout, count, spacing);
        // The points to keep: everything but the automatic ones, unless told to replace all.
        let ids = self.ids.clone();
        let keep = |p: &ElevationPoint| !replace_all && !p.auto;
        let pinned = self.pinned_markers(layout, keep);
        let ground = GroundProfile {
            heights_m: &heights,
            length_m: layout.length_m,
            closed: layout.closed,
        };
        let markers = fit_profile(&ground, &pinned, spec)?;
        let manual = pinned.len();
        self.elevation.retain(keep);
        // Add each marker that is not on a point already kept.
        let mut created = 0;
        for marker in markers {
            // A marker too close to a point that stays (measured from that point's real
            // place, the short way round a circuit) would be refused: the point stands in.
            let taken = pinned
                .iter()
                .any(|p| lap_gap(p.s, marker.s, layout) < MIN_POINT_GAP_M);
            let Some(at) = station_at(marker.s, &ids, layout).filter(|_| !taken) else {
                continue;
            };
            // A marker the document still refuses is left out; the rest of the fit stands.
            let Ok(id) = self.add_elevation_point(at, marker.height_m, layout) else {
                continue;
            };
            if let Some(point) = self.elevation.iter_mut().find(|p| p.id == id) {
                point.auto = true;
            }
            created += 1;
        }
        let steep = self.steep_after_fit(layout, count, spacing)?;
        Ok(FitOutcome {
            created,
            manual,
            steep,
        })
    }
}

impl Document {
    /// The stretches of the road, as it is now, steeper than [`REPORT_GRADE`], read at
    /// the same `count` samples `spacing_m` apart the fit used.
    fn steep_after_fit(
        &self,
        layout: &Layout,
        count: usize,
        spacing_m: f64,
    ) -> Result<Vec<SteepStretch>, EditError> {
        let baseline = self.elevation_baseline(layout)?;
        // The centre height at each sample (the mean of the edges).
        let heights: Vec<f64> = (0..count)
            .map(|i| {
                let section = baseline.section(i as f64 * spacing_m);
                f64::midpoint(section.left_m, section.right_m)
            })
            .collect();
        Ok(steep_stretches(
            &heights,
            spacing_m,
            layout.closed,
            REPORT_GRADE,
        ))
    }
}

impl Editor {
    /// Fits the road to the terrain as one undo step; see [`Document::fit_to_terrain`].
    ///
    /// # Errors
    /// See [`Document::fit_to_terrain`]; nothing changes then.
    pub fn fit_to_terrain(
        &mut self,
        spec: &FitSpec,
        shape: Option<SeamShape>,
        replace_all: bool,
        now_ms: u64,
    ) -> Result<FitOutcome, EditError> {
        self.apply_surface(Some(FIT_KEY), now_ms, |d, layout| {
            d.fit_to_terrain(spec, shape, replace_all, layout)
        })
    }
}

#[cfg(test)]
mod tests;
