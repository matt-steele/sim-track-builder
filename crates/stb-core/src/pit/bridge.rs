//! What a pit road that crosses the track is built like (T-220, T-189): the bridge's
//! deck slab, parapets, abutments and piers. Every size is adjustable and a size of
//! zero leaves that part out, so a plain deck is one setting away. The geometry is
//! made by [`structure`](super::structure); this module holds the description saved
//! with each merge and its limits.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Thickness of a new bridge's deck slab, metres.
pub const DEFAULT_DECK_THICKNESS_M: f64 = 0.8;
/// Height of a new bridge's parapets over the road, metres.
pub const DEFAULT_PARAPET_HEIGHT_M: f64 = 1.1;
/// Thickness of a new bridge's abutments along the road, metres.
pub const DEFAULT_ABUTMENT_M: f64 = 1.5;
/// Spacing of a new bridge's piers, metres; zero is none.
pub const DEFAULT_PIER_SPACING_M: f64 = 0.0;
/// Width of a new bridge's piers, metres.
pub const DEFAULT_PIER_WIDTH_M: f64 = 1.2;

/// Allowed deck slab thickness, metres; zero leaves the slab out.
pub const DECK_THICKNESS_RANGE_M: RangeInclusive<f64> = 0.0..=3.0;
/// Allowed parapet height, metres; zero leaves the parapets out.
pub const PARAPET_HEIGHT_RANGE_M: RangeInclusive<f64> = 0.0..=3.0;
/// Allowed abutment thickness, metres; zero leaves the abutments out.
pub const ABUTMENT_RANGE_M: RangeInclusive<f64> = 0.0..=10.0;
/// Allowed spacing between piers, metres; zero leaves the piers out.
pub const PIER_SPACING_RANGE_M: RangeInclusive<f64> = 0.0..=100.0;
/// Allowed pier width, metres.
pub const PIER_WIDTH_RANGE_M: RangeInclusive<f64> = 0.3..=4.0;

/// The bridge a crossing merge's road makes over the track.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Bridge {
    /// Thickness of the deck slab under the road, metres. Zero: just the road surface.
    pub deck_thickness_m: f64,
    /// Height of the concrete parapets along both edges, metres. Zero: none.
    pub parapet_height_m: f64,
    /// Thickness of the abutments at each end of the deck, metres. Zero: none.
    pub abutment_m: f64,
    /// Spacing of piers under the raised road, metres. Zero: none.
    pub pier_spacing_m: f64,
    /// Width of each pier, metres.
    pub pier_width_m: f64,
}

impl Default for Bridge {
    /// A deck with parapets and abutments, no piers.
    fn default() -> Self {
        Self {
            deck_thickness_m: DEFAULT_DECK_THICKNESS_M,
            parapet_height_m: DEFAULT_PARAPET_HEIGHT_M,
            abutment_m: DEFAULT_ABUTMENT_M,
            pier_spacing_m: DEFAULT_PIER_SPACING_M,
            pier_width_m: DEFAULT_PIER_WIDTH_M,
        }
    }
}

#[cfg(test)]
mod tests;
