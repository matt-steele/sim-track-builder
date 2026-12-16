//! Importing real ground from an elevation file, and lining it up (T-058). The import
//! samples the file over the road's box and a margin, at the track's place, and starts
//! the heights from the real height under the road, so the land begins level with it on
//! average. Importing, removing and each run of alignment changes are undo steps.

use std::io::{Read, Seek};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use super::document::EditError;
use super::state::Editor;
use crate::dem::{DemError, ImportSpec, import_heights};
use crate::ground::{HeightGrid, IMPORT_MARGIN_M, ImportedGround, MAX_SOURCE_CHARS};
use crate::layout::PlanPoint;
use crate::surface::RoadSurface;

/// Merge key for alignment changes, so one drag of a control is one undo step.
const ALIGN_KEY: &str = "terrain-import-align";
/// The starting base height is rounded to a tenth of a metre, so it reads tidily.
const DATUM_STEPS_PER_M: f64 = 10.0;

/// What an import found, for the editor to report.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundImport {
    /// Share of the area round the track the file covered (the rest carries on from
    /// its edge).
    pub covered: f64,
    /// The file's pixel size at the track, metres.
    pub file_spacing_m: f64,
    /// The spacing the heights were kept at, metres.
    pub spacing_m: f64,
    /// The base height chosen, metres above the file's sea level.
    pub datum_m: f64,
}

/// Runs `import`, turning a panic in the decoder (a bug it has on some broken file)
/// into an error, so a bad file can never take the editor down.
///
/// # Errors
/// The import's own error, or [`DemError::Unreadable`] after a panic.
pub fn guarded<T>(import: impl FnOnce() -> Result<T, DemError>) -> Result<T, DemError> {
    // Nothing the closure touches outlives a failed import, so unwinding is safe here.
    catch_unwind(AssertUnwindSafe(import)).unwrap_or_else(|_| {
        Err(DemError::Unreadable(
            "the decoder failed on this file".to_owned(),
        ))
    })
}

/// The name shown for the file at `path`: its last part, at most [`MAX_SOURCE_CHARS`].
#[must_use]
pub fn file_name(path: &str) -> String {
    // Either kind of slash separates folders.
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    name.chars().take(MAX_SOURCE_CHARS).collect()
}

impl Editor {
    /// Imports the elevation file in `reader` (named `path`, of which only the name is
    /// kept) as the track's real ground, replacing any earlier import.
    ///
    /// # Errors
    /// [`EditError::BadField`] with the reason when the track has no place or the file
    /// cannot be imported; nothing changes then.
    pub fn import_ground<R: Read + Seek>(
        &mut self,
        reader: R,
        path: &str,
        now_ms: u64,
    ) -> Result<GroundImport, EditError> {
        // Step 1: where the track is and the area to cover.
        let bad = |e: DemError| EditError::BadField(e.to_string());
        let sky = self.document().sky();
        let place = sky.location.ok_or_else(|| bad(DemError::NoPlace))?;
        let spec = ImportSpec {
            place,
            north_deg: sky.north_deg,
            area: self.import_area(),
        };
        // Step 2: read the file, then start the heights level with the road.
        let heights = guarded(|| import_heights(reader, &spec)).map_err(bad)?;
        let grid = Arc::new(heights.grid);
        let datum_m = self.road_datum(&grid);
        let ground = ImportedGround {
            source: file_name(path),
            datum_m,
            shift: (0.0, 0.0),
            grid,
        };
        let spacing_m = ground.grid.spacing_m;
        self.apply_surface(None, now_ms, |d, _| d.set_imported_ground(Some(ground)))?;
        Ok(GroundImport {
            covered: heights.covered,
            file_spacing_m: heights.file_spacing_m,
            spacing_m,
            datum_m,
        })
    }

    /// Sets the imported ground's base height and shift. Changes within a moment of
    /// each other are one undo step.
    ///
    /// # Errors
    /// [`EditError::BadField`] when there is no imported ground or a value is out of
    /// range; nothing changes then.
    pub fn align_imported_ground(
        &mut self,
        datum_m: f64,
        shift: PlanPoint,
        now_ms: u64,
    ) -> Result<(), EditError> {
        // Only the settings change; the shared grid stays as imported.
        let Some(ground) = self.document().imported_ground() else {
            return Err(EditError::BadField(
                "the track has no imported ground".to_owned(),
            ));
        };
        let moved = ImportedGround {
            datum_m,
            shift,
            ..ground.clone()
        };
        self.apply_surface(Some(ALIGN_KEY), now_ms, |d, _| {
            d.set_imported_ground(Some(moved))
        })
    }

    /// Removes the imported ground, so the land starts from the flat plane again.
    ///
    /// # Errors
    /// None in practice: removing always passes the document's checks.
    pub fn remove_imported_ground(&mut self, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_imported_ground(None))
    }

    /// The plan area an import covers: the road's box and [`IMPORT_MARGIN_M`] round it.
    #[must_use]
    pub fn import_area(&self) -> (PlanPoint, PlanPoint) {
        // The box of the road's samples, then the margin.
        let samples = &self.layout().samples;
        let (mut low, mut high) = (
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
        );
        for s in samples {
            low = (low.0.min(s.pose.x), low.1.min(s.pose.y));
            high = (high.0.max(s.pose.x), high.1.max(s.pose.y));
        }
        let m = IMPORT_MARGIN_M;
        ((low.0 - m, low.1 - m), (high.0 + m, high.1 + m))
    }

    /// The real height that, taken as 0 m, puts the real ground level with the road on
    /// average along the lap, rounded to a tenth of a metre ([`DATUM_STEPS_PER_M`]).
    fn road_datum(&self, grid: &HeightGrid) -> f64 {
        // The mean of the real ground's height over the road's along the centreline.
        let surface = self.road_surface().ok();
        let samples = &self.layout().samples;
        let total: f64 = samples
            .iter()
            .map(|s| {
                let road = surface
                    .as_ref()
                    .map_or(0.0, |r| r.height(s.s, 0.0, s.half_width, s.half_width));
                grid.height_at((s.pose.x, s.pose.y)) - road
            })
            .sum();
        let mean = total / samples.len().max(1) as f64;
        (mean * DATUM_STEPS_PER_M).round() / DATUM_STEPS_PER_M
    }
}

#[cfg(test)]
mod tests;
