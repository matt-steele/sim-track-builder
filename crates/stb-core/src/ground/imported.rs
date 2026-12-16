//! Real ground imported from an elevation file (T-058): the heights sampled round the
//! track, where they are measured from, and how far they are moved to line up with the
//! layout. It is part of the natural ground ([`Landform`](super::Landform)) in place of
//! the flat plane, so the land meets the road and the areas through the track's falloff
//! settings as it does over terrain points and relief, and the export and the 3D preview
//! see the same ground.
//!
//! The grid is shared between undo steps (it does not change after the import); only
//! the datum and the shift are edited.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde::{Deserialize, Serialize};

use super::height_grid::HeightGrid;
use super::landform::MAX_COORDINATE_M;
use crate::dem::{MAX_IMPORT_SPACING_M, MAX_PLAUSIBLE_HEIGHT_M, MIN_IMPORT_SPACING_M};
use crate::layout::PlanPoint;

/// Furthest the real ground may be moved to line it up, metres along each axis.
pub const MAX_SHIFT_M: f64 = 250.0;
/// Room beyond the land's margin for drivable areas that reach further, metres.
const AREA_ROOM_M: f64 = 50.0;
/// How far past the road the import samples the ground, metres: the land's own margin,
/// room for the drivable areas, and the most the ground may be moved.
pub const IMPORT_MARGIN_M: f64 = super::land::LAND_MARGIN_M + AREA_ROOM_M + MAX_SHIFT_M;
/// Longest file name kept with the import.
pub const MAX_SOURCE_CHARS: usize = 200;

/// Real ground from an elevation file.
#[derive(Debug, Clone)]
pub struct ImportedGround {
    /// The file it came from (its name only), for the editor to show.
    pub source: String,
    /// The real height that is 0 m in the track, metres above the file's sea level.
    pub datum_m: f64,
    /// How far the real ground is moved on the plan (east, north), metres.
    pub shift: PlanPoint,
    /// The heights, in real metres, on the plan as imported.
    pub grid: Arc<HeightGrid>,
}

impl PartialEq for ImportedGround {
    /// Equal settings and the same heights (the shared grid is compared by address first).
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
            && self.datum_m == other.datum_m
            && self.shift == other.shift
            && (Arc::ptr_eq(&self.grid, &other.grid) || self.grid == other.grid)
    }
}

impl ImportedGround {
    /// Checks every value is usable.
    ///
    /// # Errors
    /// A message saying what is wrong, for the editor to show.
    pub fn check(&self) -> Result<(), String> {
        // The settings, then the grid.
        if self.source.chars().count() > MAX_SOURCE_CHARS {
            return Err(format!(
                "the file name may be at most {MAX_SOURCE_CHARS} characters"
            ));
        }
        if !(-MAX_PLAUSIBLE_HEIGHT_M..=MAX_PLAUSIBLE_HEIGHT_M).contains(&self.datum_m) {
            return Err(format!(
                "the base height must be between -{MAX_PLAUSIBLE_HEIGHT_M} m and {MAX_PLAUSIBLE_HEIGHT_M} m"
            ));
        }
        let shifted = |v: f64| (-MAX_SHIFT_M..=MAX_SHIFT_M).contains(&v);
        if !(shifted(self.shift.0) && shifted(self.shift.1)) {
            return Err(format!(
                "the ground may be moved at most {MAX_SHIFT_M} m each way"
            ));
        }
        self.grid.check(
            MAX_COORDINATE_M,
            (MIN_IMPORT_SPACING_M, MAX_IMPORT_SPACING_M),
        )
    }

    /// The real ground's height at plan point `p`, metres above the datum.
    #[must_use]
    pub fn height_at(&self, p: PlanPoint) -> f64 {
        self.grid
            .height_at((p.0 - self.shift.0, p.1 - self.shift.1))
            - self.datum_m
    }

    /// The lowest and highest [`height_at`](Self::height_at) can give, metres.
    #[must_use]
    pub fn height_range(&self) -> (f64, f64) {
        let (low, high) = self.grid.height_range();
        (low - self.datum_m, high - self.datum_m)
    }
}

/// How the imported ground is written in a save (`terrainImport`): the settings, the
/// grid's place and size, and its levels as base64 of little-endian 16-bit numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedGroundSave {
    /// See [`ImportedGround::source`].
    pub source: String,
    /// See [`ImportedGround::datum_m`].
    pub datum_m: f64,
    /// East part of [`ImportedGround::shift`].
    pub shift_east_m: f64,
    /// North part of [`ImportedGround::shift`].
    pub shift_north_m: f64,
    /// Plan east of the grid's south-west node.
    pub east_m: f64,
    /// Plan north of the grid's south-west node.
    pub north_m: f64,
    /// See [`HeightGrid::spacing_m`].
    pub spacing_m: f64,
    /// See [`HeightGrid::cols`].
    pub cols: usize,
    /// See [`HeightGrid::rows`].
    pub rows: usize,
    /// See [`HeightGrid::low_m`].
    pub low_m: f64,
    /// See [`HeightGrid::step_m`].
    pub step_m: f64,
    /// The levels, base64.
    pub levels: String,
}

impl From<&ImportedGround> for ImportedGroundSave {
    /// The save form of `ground`.
    fn from(ground: &ImportedGround) -> Self {
        let g = &ground.grid;
        let bytes: Vec<u8> = g.levels.iter().flat_map(|l| l.to_le_bytes()).collect();
        Self {
            source: ground.source.clone(),
            datum_m: ground.datum_m,
            shift_east_m: ground.shift.0,
            shift_north_m: ground.shift.1,
            east_m: g.origin.0,
            north_m: g.origin.1,
            spacing_m: g.spacing_m,
            cols: g.cols,
            rows: g.rows,
            low_m: g.low_m,
            step_m: g.step_m,
            levels: BASE64.encode(bytes),
        }
    }
}

impl ImportedGroundSave {
    /// The imported ground this save holds, when its levels decode and it passes
    /// [`ImportedGround::check`].
    #[must_use]
    pub fn ground(&self) -> Option<ImportedGround> {
        // Step 1: decode the levels, refusing more than a grid may hold before decoding.
        let most = super::height_grid::MAX_GRID_NODES * 2;
        if self.levels.len() > most.div_ceil(3) * 4 {
            return None;
        }
        let bytes = BASE64.decode(&self.levels).ok()?;
        let levels = bytes
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect();
        // Step 2: rebuild and check it.
        let ground = ImportedGround {
            source: self.source.clone(),
            datum_m: self.datum_m,
            shift: (self.shift_east_m, self.shift_north_m),
            grid: Arc::new(HeightGrid {
                origin: (self.east_m, self.north_m),
                spacing_m: self.spacing_m,
                cols: self.cols,
                rows: self.rows,
                low_m: self.low_m,
                step_m: self.step_m,
                levels,
            }),
        };
        ground.check().ok().map(|()| ground)
    }
}

#[cfg(test)]
mod tests;
