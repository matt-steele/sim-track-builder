//! The tree card atlas (T-043): one image holding a card per tree species, two cells
//! across and two down in [`TreeSpecies::ALL`] order, generated here so trees need
//! no art assets (Matt's choice: original, offline, no licence questions).
//!
//! Each card is a silhouette (a crown shape per species over a trunk) filled with
//! clustered leaf blobs from fractal noise: ragged and see-through at the crown's
//! edge, darker towards the middle and the bottom, alpha cut out. Clear pixels carry
//! the species' leaf colour rather than black, so filtered edges never show a dark
//! halo. Output is deterministic.

use super::procedural::fractal;
use super::{Image, MAX_SIDE};
use crate::scenery::TreeSpecies;

/// Cells across (and down) the atlas.
pub const TREE_ATLAS_CELLS: u32 = 2;
/// Share of a cell left clear round its card, so filtering never reads the next cell.
pub const TREE_CELL_INSET: f64 = 0.01;
/// Noise seed of the leaf blobs (past the surface and wall textures' seeds).
const LEAF_SEED: u32 = 21;
/// Leaf detail across the atlas: the noise is read this many times finer than the
/// atlas, so each card holds many small clusters.
const BLOB_SCALE: f32 = 6.0;
/// How far noise moves the crown's ragged edge, as a share of the crown's half-width.
const EDGE_NOISE: f32 = 0.9;
/// How deep into the crown, as a share of its half-width, noise may cut the edge.
const EDGE_CUT: f32 = 0.15;
/// Noise above this at the crown's edge is a gap between leaf clusters.
const HOLE_CUT: f32 = 0.62;
/// How much harder a gap is to open per unit of depth into the crown.
const HOLE_DEPTH: f32 = 0.25;
/// Darkest a leaf gets (at the crown's middle and foot), as a share of its colour.
const SHADE_MIN: f32 = 0.45;
/// How much a leaf's light grows from the crown's foot to its top.
const LIGHT_UP: f32 = 0.45;
/// How much a leaf's light grows from the crown's middle to its edge.
const LIGHT_EDGE: f32 = 0.25;
/// How much the leaf blobs' noise adds to a leaf's light.
const LIGHT_BLOBS: f32 = 0.6;
/// Blob noise below this darkens a leaf, above it lightens it.
const BLOB_DARK: f32 = 0.3;
/// Bark colour (R, G, B).
const BARK: [f32; 3] = [78.0, 60.0, 44.0];
/// Bark colour swing from noise.
const BARK_RANGE: f32 = 22.0;
/// Share of the leaf colour clear pixels carry.
const CLEAR_SHADE: f32 = 0.6;
/// A card position well outside every silhouette.
const OUTSIDE: f32 = 2.0;
/// Fully opaque alpha.
const OPAQUE: f32 = 255.0;
/// Fully clear alpha.
const CLEAR: f32 = 0.0;

/// A crown's outline up the card.
#[derive(Debug, Clone, Copy)]
enum Crown {
    /// An ellipse: its middle's height, half-width and half-height, shares of the card.
    Ellipse(f32, f32, f32),
    /// A spindle from `foot` up to a point at the top, widest at `widest`, `width` across.
    Spindle {
        /// Height of its foot.
        foot: f32,
        /// Height where it is widest.
        widest: f32,
        /// Its widest half-width.
        width: f32,
    },
    /// A cone of `tiers` tiers from `foot` to a point at the top, each tier widest at
    /// its foot and narrowed by `step` at its top.
    Tiers {
        /// Height of the lowest tier's foot.
        foot: f32,
        /// Half-width at the foot.
        width: f32,
        /// Number of tiers.
        tiers: f32,
        /// How much each tier narrows towards its top, as a share.
        step: f32,
    },
}

/// What one species' card looks like.
#[derive(Debug, Clone, Copy)]
struct Silhouette {
    /// The crown's outline.
    crown: Crown,
    /// The trunk's top, a share of the card's height.
    trunk_top: f32,
    /// The trunk's half-width, a share of the card's half-width.
    trunk_half: f32,
    /// The base leaf colour (R, G, B).
    leaf: [f32; 3],
}

/// A round broadleaf crown on a bare trunk.
const BROADLEAF: Silhouette = Silhouette {
    crown: Crown::Ellipse(0.62, 0.96, 0.37),
    trunk_top: 0.4,
    trunk_half: 0.06,
    leaf: [70.0, 112.0, 44.0],
};
/// A tall, dark spindle on a short trunk.
const CYPRESS: Silhouette = Silhouette {
    crown: Crown::Spindle {
        foot: 0.04,
        widest: 0.25,
        width: 0.95,
    },
    trunk_top: 0.1,
    trunk_half: 0.05,
    leaf: [42.0, 74.0, 40.0],
};
/// Four tiers of needles over a long bare trunk.
const PINE: Silhouette = Silhouette {
    crown: Crown::Tiers {
        foot: 0.3,
        width: 0.92,
        tiers: 4.0,
        step: 0.35,
    },
    trunk_top: 0.55,
    trunk_half: 0.05,
    leaf: [46.0, 82.0, 48.0],
};
/// A low, wide, light green dome.
const SHRUB: Silhouette = Silhouette {
    crown: Crown::Ellipse(0.45, 0.98, 0.44),
    trunk_top: 0.1,
    trunk_half: 0.03,
    leaf: [82.0, 110.0, 50.0],
};
/// How sharply a spindle narrows to its point.
const SPINDLE_TAPER: f32 = 0.7;

/// The card of `species`.
fn silhouette(species: TreeSpecies) -> Silhouette {
    match species {
        TreeSpecies::Broadleaf => BROADLEAF,
        TreeSpecies::Cypress => CYPRESS,
        TreeSpecies::Pine => PINE,
        TreeSpecies::Shrub => SHRUB,
    }
}

/// The base leaf colour (R, G, B) of `species`.
fn leaf_colour(species: TreeSpecies) -> [f32; 3] {
    silhouette(species).leaf
}

/// The crown's half-width at height `y` (0 at the card's foot, 1 at its top), as a
/// share of the card's half-width; 0 where there is no crown.
fn crown_half_width(species: TreeSpecies, y: f32) -> f32 {
    match silhouette(species).crown {
        Crown::Ellipse(middle, rx, ry) => {
            let t = (y - middle) / ry;
            if t.abs() < 1.0 {
                rx * (1.0 - t * t).sqrt()
            } else {
                0.0
            }
        }
        Crown::Spindle {
            foot,
            widest,
            width,
        } => {
            if (foot..1.0).contains(&y) {
                width * (1.0 - y).powf(SPINDLE_TAPER) * (y / widest).min(1.0).sqrt()
            } else {
                0.0
            }
        }
        Crown::Tiers {
            foot,
            width,
            tiers,
            step,
        } => {
            if (foot..1.0).contains(&y) {
                let up = (y - foot) / (1.0 - foot);
                width * (1.0 - up) * (1.0 - step * (up * tiers).fract())
            } else {
                0.0
            }
        }
    }
}

/// The trunk's top (share of the card's height) and half-width (share of its half-width).
fn trunk(species: TreeSpecies) -> (f32, f32) {
    let s = silhouette(species);
    (s.trunk_top, s.trunk_half)
}

/// `colour` times `shade`, with `alpha`.
fn shaded(colour: [f32; 3], shade: f32, alpha: f32) -> [f32; 4] {
    let [red, green, blue] = colour.map(|c| c * shade);
    [red, green, blue, alpha]
}

/// The RGBA colour of `species`' card at `(across, up)`: `across` from -1 (left) to
/// 1 (right), `up` from 0 (foot) to 1 (top); `at` is the atlas position, for the noise.
fn card_pixel(species: TreeSpecies, across: f32, up: f32, at: (f32, f32)) -> [f32; 4] {
    let leaf = leaf_colour(species);
    let half = crown_half_width(species, up);
    let (top, trunk_half) = trunk(species);
    let in_trunk = up < top && across.abs() < trunk_half;
    // Noise is the slow part, so only pixels that may be solid read it.
    if half <= 0.0 && !in_trunk {
        return shaded(leaf, CLEAR_SHADE, CLEAR);
    }
    let blobs = fractal(at.0 * BLOB_SCALE, at.1 * BLOB_SCALE, LEAF_SEED);
    if half > 0.0 {
        // Step 1: how deep inside the crown, 1 in the middle and 0 at its edge; the
        // edge is ragged, and gaps open between clusters towards it.
        let depth = 1.0 - across.abs() / half;
        let ragged = depth + (blobs - 0.5) * EDGE_NOISE * EDGE_CUT * 2.0;
        let hole = blobs > HOLE_CUT + depth * HOLE_DEPTH;
        if ragged > EDGE_CUT && !hole {
            // Step 2: lit towards the top and the edge, with the blobs' own light and shade.
            let light =
                (LIGHT_UP * up + LIGHT_EDGE * (1.0 - depth) + LIGHT_BLOBS * (blobs - BLOB_DARK))
                    .clamp(0.0, 1.0);
            return shaded(leaf, SHADE_MIN + (1.0 - SHADE_MIN) * light, OPAQUE);
        }
    }
    if in_trunk {
        let grain = (blobs - 0.5) * 2.0 * BARK_RANGE;
        return shaded(BARK.map(|c| c + grain), 1.0, OPAQUE);
    }
    // Clear, but carrying the leaf colour so filtered edges never darken.
    shaded(leaf, CLEAR_SHADE, CLEAR)
}

/// The top-left corner of `species`' cell in the atlas, as texture coordinates
/// (`v` down from the top), and the cell's side, 0 to 1.
#[must_use]
pub fn tree_cell(species: TreeSpecies) -> (f64, f64, f64) {
    let cells = TREE_ATLAS_CELLS as usize;
    let side = 1.0 / f64::from(TREE_ATLAS_CELLS);
    let index = species.index();
    (
        (index % cells) as f64 * side,
        (index / cells) as f64 * side,
        side,
    )
}

/// The tree card atlas, `size` pixels square (clamped to a whole number of cells
/// and to [`MAX_SIDE`]).
///
/// # Panics
///
/// Never: the side is clamped, so the data always fits.
#[must_use]
pub fn tree_atlas(size: u32) -> Image {
    let cell = (size.clamp(TREE_ATLAS_CELLS, MAX_SIDE) / TREE_ATLAS_CELLS).max(1);
    let size = cell * TREE_ATLAS_CELLS;
    let inset = TREE_CELL_INSET as f32 * size as f32;
    let span = cell as f32 - 2.0 * inset;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for species in TreeSpecies::ALL {
        let (u0, v0, _) = tree_cell(species);
        let (px, py) = ((u0 * f64::from(size)) as u32, (v0 * f64::from(size)) as u32);
        for j in 0..cell {
            for i in 0..cell {
                // Step 1: the pixel's place on the card, the inset left clear.
                let across = ((i as f32 + 0.5 - inset) / span) * 2.0 - 1.0;
                let up = 1.0 - (j as f32 + 0.5 - inset) / span;
                let at = ((px + i) as f32 / size as f32, (py + j) as f32 / size as f32);
                let inside = (-1.0..=1.0).contains(&across) && (0.0..=1.0).contains(&up);
                // Outside the card's inset area the pixel is clear.
                let c = if inside {
                    card_pixel(species, across, up, at)
                } else {
                    card_pixel(species, OUTSIDE, -OUTSIDE, at)
                };
                // Step 2: into the atlas.
                let at = (((py + j) * size + px + i) * 4) as usize;
                for (k, value) in c.iter().enumerate() {
                    rgba[at + k] = value.clamp(0.0, 255.0).round() as u8;
                }
            }
        }
    }
    // The side is a whole number of cells within the limit, so this always holds.
    Image::new(size, size, rgba).expect("atlas size is valid")
}

#[cfg(test)]
mod tests;
