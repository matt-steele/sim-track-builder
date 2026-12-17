//! The tunnel built where the track passes under itself (T-192): the lower road is
//! roofed and walled in under the bridge deck above it. A wall thickness of zero builds
//! no tunnel, so a track keeps its open bridge unless one is asked for. The geometry is
//! made by [`structure`](super::structure); this module holds the saved settings and
//! their limits.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Thickness of a new tunnel's walls, metres; zero is no tunnel.
pub const DEFAULT_WALL_THICKNESS_M: f64 = 0.0;
/// Thickness of a tunnel's roof slab, metres.
pub const DEFAULT_ROOF_THICKNESS_M: f64 = 0.5;
/// Room left between the lower road's edge and a tunnel wall, metres.
pub const DEFAULT_SIDE_GAP_M: f64 = 0.5;

/// Allowed wall thickness, metres; zero builds no tunnel.
pub const WALL_THICKNESS_RANGE_M: RangeInclusive<f64> = 0.0..=2.0;
/// Allowed roof thickness, metres.
pub const ROOF_THICKNESS_RANGE_M: RangeInclusive<f64> = 0.2..=2.0;
/// Allowed room between the road's edge and a wall, metres.
pub const SIDE_GAP_RANGE_M: RangeInclusive<f64> = 0.0..=3.0;

/// The tunnel the road makes under itself.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tunnel {
    /// Thickness of the walls along both sides of the road, metres. Zero: no tunnel.
    pub wall_thickness_m: f64,
    /// Thickness of the roof slab, metres.
    pub roof_thickness_m: f64,
    /// Room between the road's edge and each wall, metres.
    pub side_gap_m: f64,
}

impl Default for Tunnel {
    /// No tunnel: the crossing is an open bridge.
    fn default() -> Self {
        Self {
            wall_thickness_m: DEFAULT_WALL_THICKNESS_M,
            roof_thickness_m: DEFAULT_ROOF_THICKNESS_M,
            side_gap_m: DEFAULT_SIDE_GAP_M,
        }
    }
}

impl Tunnel {
    /// Whether this builds a tunnel at all.
    #[must_use]
    pub fn is_built(&self) -> bool {
        self.wall_thickness_m > 0.0
    }
}

#[cfg(test)]
mod tests;
