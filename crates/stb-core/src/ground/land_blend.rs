//! The land's falloff settings, saved with the track (T-164): how wide the land's blend
//! back to its own height is, the steepest embankment it may make, and the widest gap
//! between two roads it grades straight across. The 3D preview's ground and the
//! export's land both take them, so the two stay alike.

use serde::{Deserialize, Serialize};

use super::land::{LAND_BLEND_M, LAND_GAP_FILL_M, LAND_MAX_BLEND_M, LAND_MAX_SLOPE, LandSpec};
use crate::terrain::ConformSpec;

/// Narrowest falloff width the editor offers, metres.
pub const MIN_FALLOFF_WIDTH_M: f64 = 5.0;
/// Widest falloff width the editor offers, metres: the widest an embankment may grow.
pub const MAX_FALLOFF_WIDTH_M: f64 = LAND_MAX_BLEND_M;
/// Gentlest "steepest bank" the editor offers (rise over run).
pub const MIN_MAX_SLOPE: f64 = 0.1;
/// Steepest "steepest bank" the editor offers (rise over run, about 56 degrees).
pub const MAX_MAX_SLOPE: f64 = 1.5;
/// Widest gap the editor lets the land grade straight across, metres; 0 turns it off.
pub const MAX_GAP_FILL_M: f64 = 150.0;

/// How the land falls away from the road and the areas. Field names are camelCase in
/// a save (`landBlend`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LandBlend {
    /// Narrowest distance past the shoulder over which the land returns to its own
    /// height, metres.
    pub width_m: f64,
    /// Steepest embankment (rise over run); beside a road far above or below the land
    /// the falloff widens to keep within it.
    pub max_slope: f64,
    /// Widest gap between two roads (or a road and an area) graded straight across
    /// instead of dipping towards the land's own height, metres; 0 turns it off.
    pub gap_fill_m: f64,
}

impl Default for LandBlend {
    /// The land's defaults: a 20 m falloff, a 0.6 steepest bank, gaps up to 50 m graded.
    fn default() -> Self {
        Self {
            width_m: LAND_BLEND_M,
            max_slope: LAND_MAX_SLOPE,
            gap_fill_m: LAND_GAP_FILL_M,
        }
    }
}

impl LandBlend {
    /// Checks every value is within the editor's ranges (which also refuses NaN).
    ///
    /// # Errors
    /// A message naming the first value out of range.
    pub fn check(&self) -> Result<(), String> {
        // Range tests fail for NaN too.
        if !(MIN_FALLOFF_WIDTH_M..=MAX_FALLOFF_WIDTH_M).contains(&self.width_m) {
            return Err(format!(
                "the falloff width must be between {MIN_FALLOFF_WIDTH_M} m and {MAX_FALLOFF_WIDTH_M} m"
            ));
        }
        if !(MIN_MAX_SLOPE..=MAX_MAX_SLOPE).contains(&self.max_slope) {
            return Err(format!(
                "the steepest bank must be between {MIN_MAX_SLOPE} and {MAX_MAX_SLOPE}"
            ));
        }
        if !(0.0..=MAX_GAP_FILL_M).contains(&self.gap_fill_m) {
            return Err(format!(
                "the widest graded gap must be between 0 m and {MAX_GAP_FILL_M} m"
            ));
        }
        Ok(())
    }

    /// `spec` with these settings: the falloff width, steepest bank and graded gap. The
    /// widest blend never drops below the width, so a wide falloff still applies.
    #[must_use]
    pub fn land(&self, spec: LandSpec) -> LandSpec {
        LandSpec {
            blend_m: self.width_m,
            max_blend_m: spec.max_blend_m.max(self.width_m),
            max_slope: self.max_slope,
            gap_fill_m: self.gap_fill_m,
            ..spec
        }
    }

    /// `spec` (the 3D preview's ground) with these settings, as [`Self::land`].
    #[must_use]
    pub fn conform(&self, spec: ConformSpec) -> ConformSpec {
        ConformSpec {
            blend_m: self.width_m,
            max_blend_m: spec.max_blend_m.max(self.width_m),
            max_slope: self.max_slope,
            gap_fill_m: self.gap_fill_m,
            ..spec
        }
    }
}

#[cfg(test)]
mod tests;
