//! A coloured mesh of one field for the 3D preview: the wetness index or the solar load
//! drawn over the ground, so the maps the placement rules read can be checked by eye.

use super::{DRY_TWI, Field, WET_TWI};
use crate::terrain::Heightfield;

/// Which field the overlay colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayKind {
    /// The topographic wetness index: tan (dry) to blue (wet).
    Wetness,
    /// The solar load: blue (shaded) through white (level) to orange (sunny).
    Sun,
}

impl OverlayKind {
    /// The kind a name asks for (`"wetness"` or `"sun"`), or `None`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "wetness" => Some(Self::Wetness),
            "sun" => Some(Self::Sun),
            _ => None,
        }
    }
}

/// Metres the overlay floats above the ground so it never z-fights with it.
pub const OVERLAY_LIFT_M: f64 = 0.4;
/// Opacity of every overlay colour, 0 to 1.
pub const OVERLAY_ALPHA: f32 = 0.6;
/// Solar load shown as fully shaded (blue).
pub const SUN_SHADED: f32 = 0.5;
/// Solar load shown as fully sunny (orange).
pub const SUN_SUNNY: f32 = 1.5;
/// Colour of dry ground (tan), linear 0..1 RGB.
const DRY_RGB: [f32; 3] = [0.76, 0.65, 0.42];
/// Colour of wet ground (blue).
const WET_RGB: [f32; 3] = [0.12, 0.35, 0.85];
/// Colour of shaded ground.
const SHADED_RGB: [f32; 3] = [0.15, 0.3, 0.8];
/// Colour of level ground in the sun map.
const LEVEL_RGB: [f32; 3] = [0.95, 0.95, 0.95];
/// Colour of sunny ground.
const SUNNY_RGB: [f32; 3] = [0.95, 0.5, 0.1];

/// A triangle mesh with a colour per vertex.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OverlayMesh {
    /// Vertex positions (x, y, z) in the world.
    pub positions: Vec<[f32; 3]>,
    /// Vertex colours (r, g, b, a).
    pub colours: Vec<[f32; 4]>,
    /// Triangle corners, three per triangle, counter-clockwise seen from above.
    pub indices: Vec<u32>,
}

/// Mixes `a` into `b` by `t` (0 gives `a`, 1 gives `b`).
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    // `a * (1 - t) + b * t` hits both ends exactly.
    [0, 1, 2].map(|i| a[i] * (1.0 - t) + b[i] * t)
}

/// The colour of `value` on the ramp for `kind`, with [`OVERLAY_ALPHA`].
#[must_use]
pub fn ramp_colour(kind: OverlayKind, value: f32) -> [f32; 4] {
    // Wetness is one ramp; the sun's goes shaded to level below 1 and level to sunny above.
    let rgb = match kind {
        OverlayKind::Wetness => {
            let t = ((value - DRY_TWI as f32) / (WET_TWI - DRY_TWI) as f32).clamp(0.0, 1.0);
            mix(DRY_RGB, WET_RGB, t)
        }
        OverlayKind::Sun if value < 1.0 => {
            let t = ((value - SUN_SHADED) / (1.0 - SUN_SHADED)).clamp(0.0, 1.0);
            mix(SHADED_RGB, LEVEL_RGB, t)
        }
        OverlayKind::Sun => {
            let t = ((value - 1.0) / (SUN_SUNNY - 1.0)).clamp(0.0, 1.0);
            mix(LEVEL_RGB, SUNNY_RGB, t)
        }
    };
    [rgb[0], rgb[1], rgb[2], OVERLAY_ALPHA]
}

/// The overlay of `field` over `ground` (both on the same grid): one coloured vertex per
/// node, [`OVERLAY_LIFT_M`] above the ground, and a pair of triangles per cell whose four
/// corners all pass `keep(x, z)` (the preview leaves out ground the road is fitted into).
#[must_use]
pub fn overlay_mesh(
    ground: &Heightfield,
    field: &Field,
    kind: OverlayKind,
    keep: &dyn Fn(f64, f64) -> bool,
) -> OverlayMesh {
    // One vertex per node, then the cells whose corners are all kept.
    let spec = *ground.spec();
    let mut mesh = OverlayMesh::default();
    let mut kept = Vec::with_capacity(spec.cols * spec.rows);
    for row in 0..spec.rows {
        for col in 0..spec.cols {
            let at = ground.node_position(col, row);
            kept.push(keep(at.x, at.z));
            mesh.positions
                .push([at.x as f32, (at.y + OVERLAY_LIFT_M) as f32, at.z as f32]);
            mesh.colours.push(ramp_colour(kind, field.get(col, row)));
        }
    }
    for row in 0..spec.rows - 1 {
        for col in 0..spec.cols - 1 {
            let a = (row * spec.cols + col) as u32;
            let (b, c, d) = (a + 1, a + spec.cols as u32, a + spec.cols as u32 + 1);
            if [a, b, c, d].iter().all(|&i| kept[i as usize]) {
                // Winding faces up (+Y) with +Z toward the viewer's south.
                mesh.indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests;
