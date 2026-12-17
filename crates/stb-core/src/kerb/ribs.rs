//! Ribs across a kerb (T-233): raised bands square to the direction of travel, with a
//! height, a width along the road and a spacing, repeating along the kerb.

use serde::{Deserialize, Serialize};

/// Shallowest a rib may be, metres.
pub const MIN_RIB_HEIGHT_M: f64 = 0.005;
/// Tallest a rib may stand above the kerb's surface, metres.
pub const MAX_RIB_HEIGHT_M: f64 = 0.05;
/// Narrowest a rib may be along the road, metres.
pub const MIN_RIB_WIDTH_M: f64 = 0.05;
/// Widest a rib may be along the road, metres.
pub const MAX_RIB_WIDTH_M: f64 = 0.5;
/// Closest the starts of two ribs may be, metres.
pub const MIN_RIB_SPACING_M: f64 = 0.15;
/// Furthest apart the starts of two ribs may be, metres.
pub const MAX_RIB_SPACING_M: f64 = 2.0;
/// Least gap between one rib's end and the next one's start, metres.
pub const MIN_RIB_GAP_M: f64 = 0.05;

/// Raised bands across a kerb, square to the direction of travel: high bands (ribs) and
/// low bands between them, repeating along the kerb.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ribs {
    /// How far a rib stands above the kerb's surface, metres.
    pub height_m: f64,
    /// How wide a rib is along the road, metres.
    pub width_m: f64,
    /// Distance from the start of one rib to the start of the next, metres (the
    /// frequency: a rib width plus the low band after it).
    pub spacing_m: f64,
}

impl Default for Ribs {
    /// A typical rumble strip: 2 cm ribs 15 cm wide every 40 cm.
    fn default() -> Self {
        Self {
            height_m: 0.02,
            width_m: 0.15,
            spacing_m: 0.4,
        }
    }
}

impl Ribs {
    /// Checks the numbers: each in its range, and a low band of at least
    /// [`MIN_RIB_GAP_M`] between ribs.
    ///
    /// # Errors
    /// A sentence for the user naming what is out of range.
    pub fn check(&self) -> Result<(), String> {
        let in_range = |v: f64, low: f64, high: f64| (low..=high).contains(&v);
        if !in_range(self.height_m, MIN_RIB_HEIGHT_M, MAX_RIB_HEIGHT_M) {
            return Err(format!(
                "a rib's height must be {MIN_RIB_HEIGHT_M} to {MAX_RIB_HEIGHT_M} m"
            ));
        }
        if !in_range(self.width_m, MIN_RIB_WIDTH_M, MAX_RIB_WIDTH_M) {
            return Err(format!(
                "a rib's width must be {MIN_RIB_WIDTH_M} to {MAX_RIB_WIDTH_M} m"
            ));
        }
        if !in_range(self.spacing_m, MIN_RIB_SPACING_M, MAX_RIB_SPACING_M)
            || self.spacing_m < self.width_m + MIN_RIB_GAP_M
        {
            return Err(format!(
                "ribs must start {MIN_RIB_SPACING_M} to {MAX_RIB_SPACING_M} m apart, with at least {MIN_RIB_GAP_M} m between one and the next"
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
