//! Terrain fields for vegetation placement: per-node maps worked out from the ground's
//! heights (the vegetation design note, phase 1).
//!
//! Plants grow where the slope, sun, water and soil let them. From a [`Heightfield`]
//! this module makes seven maps on the same grid: [`Fields::slope`], [`Fields::aspect`],
//! [`Fields::solar`] load, D8 [`Fields::flow`] accumulation, the topographic wetness index
//! ([`Fields::twi`]), [`Fields::soil_depth`] and the [`Fields::erosion`] index. They are
//! engine-free and deterministic; the placement rules (later phases) read them.
//!
//! The sun and soil maps are proxies, not simulations: the solar load ignores cast shadows
//! and the soil depth is a rule of thumb from slope and wetness (see each module).

mod field;
mod flow;
mod overlay;
mod slope;
mod solar;
mod wetness;

use crate::terrain::Heightfield;

pub use field::Field;
pub use flow::flow_accumulation;
pub use overlay::{
    OVERLAY_ALPHA, OVERLAY_LIFT_M, OverlayKind, OverlayMesh, SUN_SHADED, SUN_SUNNY, overlay_mesh,
    ramp_colour,
};
pub use slope::slope_aspect;
pub use solar::{SolarSpec, solar_load};
pub use wetness::{erosion_index, soil_depth, wetness_index};

/// Aspect value of a node with no downhill direction (level ground), degrees.
pub const FLAT_ASPECT_DEG: f32 = -1.0;
/// Smallest slope (rise over run) the wetness and erosion maths divide by, so level
/// ground reads as very wet rather than infinite.
pub const MIN_SLOPE_GRADIENT: f64 = 0.001;
/// Slope (rise over run) at and above which soil is at its thinnest.
pub const BARE_SLOPE_GRADIENT: f64 = 0.8;
/// Thinnest soil, metres (bare rock and scree).
pub const MIN_SOIL_DEPTH_M: f64 = 0.05;
/// Deepest soil, metres (flat, wet valley floor).
pub const MAX_SOIL_DEPTH_M: f64 = 2.0;
/// Wetness index at and below which ground counts as dry for the soil rule.
pub const DRY_TWI: f64 = 4.0;
/// Wetness index at and above which ground counts as wet for the soil rule.
pub const WET_TWI: f64 = 14.0;
/// Share of the soil depth a perfectly dry node keeps (the rest comes with wetness).
pub const DRY_SOIL_SHARE: f64 = 0.4;

/// Every terrain field on one grid.
#[derive(Debug, Clone, PartialEq)]
pub struct Fields {
    /// Slope angle, degrees from level (0 to 90).
    pub slope: Field,
    /// Compass bearing the slope faces (downhill), degrees clockwise from north;
    /// [`FLAT_ASPECT_DEG`] on level ground.
    pub aspect: Field,
    /// Sun received over a day relative to level ground (1 is level; south-facing
    /// slopes in the northern hemisphere exceed 1).
    pub solar: Field,
    /// Cells draining through each node, itself included (D8 flow accumulation).
    pub flow: Field,
    /// Topographic wetness index, `ln(catchment width / slope)`; higher is wetter.
    pub twi: Field,
    /// Estimated soil depth, metres.
    pub soil_depth: Field,
    /// Stream-power erosion index, `ln(1 + catchment width * slope)`.
    pub erosion: Field,
}

/// Works out every field for `ground`, with the sun described by `sun`.
#[must_use]
pub fn compute_fields(ground: &Heightfield, sun: &SolarSpec) -> Fields {
    // Each map builds on the ones before it: slope first, then water, then soil.
    let spec = *ground.spec();
    let (slope, aspect) = slope_aspect(ground);
    let solar = solar_load(ground, sun);
    let flow = flow_accumulation(ground);
    let twi = wetness_index(&slope, &flow, spec.spacing_m);
    let soil_depth = soil_depth(&slope, &twi);
    let erosion = erosion_index(&slope, &flow, spec.spacing_m);
    Fields {
        slope,
        aspect,
        solar,
        flow,
        twi,
        soil_depth,
        erosion,
    }
}

#[cfg(test)]
mod tests;
