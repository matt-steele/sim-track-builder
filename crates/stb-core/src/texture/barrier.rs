//! Procedural wall, barrier and fence textures (T-022), so walls need no art assets.
//!
//! Each texture covers [`crate::wall::WALL_TILE_M`] of wall along and up, and tiles
//! both ways. The Armco and catch fence textures are mostly see-through (alpha 0)
//! and are drawn with an alpha-tested material. Output is deterministic.

use super::Image;
use super::procedural::fractal;

/// Concrete's base grey and how far noise moves it, 0 to 255.
const CONCRETE_BASE: f32 = 168.0;
/// Concrete grey swing from noise.
const CONCRETE_RANGE: f32 = 26.0;
/// Noise seed of the concrete texture (past the surface textures' seeds).
const CONCRETE_SEED: u32 = 11;
/// Rows of tyres up one texture repeat (2 m of wall: tyres about 0.25 m high).
const TYRE_ROWS: f32 = 8.0;
/// Darkest and lightest rubber grey across one tyre row.
const TYRE_GREYS: (f32, f32) = (14.0, 46.0);
/// Noise seed of the tyre texture.
const TYRE_SEED: u32 = 12;
/// Share of the texture's height, from the top, that the Armco rail covers (0.32 m of 2 m).
const RAIL_SHARE: f32 = 0.16;
/// Number of W-profile ridges along the rail's height.
const RAIL_RIDGES: f32 = 3.0;
/// Rail steel's darkest and lightest grey.
const RAIL_GREYS: (f32, f32) = (130.0, 205.0);
/// Share of the texture's width a post covers (one post per repeat, 0.1 m of 2 m).
const POST_SHARE: f32 = 0.05;
/// Post colour (R, G, B): dark galvanised steel.
const POST_COLOUR: [f32; 3] = [88.0, 92.0, 96.0];
/// Diamonds of fence mesh across one repeat, each way.
const MESH_CELLS: f32 = 16.0;
/// Width of a mesh wire, as a share of one diamond.
const WIRE_SHARE: f32 = 0.12;
/// Wire colour (R, G, B): pale galvanised steel.
const WIRE_COLOUR: [f32; 3] = [176.0, 180.0, 184.0];
/// Share of the fence texture's height, from the top, its top rail covers.
const FENCE_RAIL_SHARE: f32 = 0.015;
/// Fully opaque alpha.
const OPAQUE: f32 = 255.0;
/// Fully clear alpha.
const CLEAR: f32 = 0.0;

/// Builds a square image whose pixel at texture position `(u, v)` (0..1, `v` down
/// from the top) is `colour(u, v)` as RGBA.
fn pattern(size: u32, colour: impl Fn(f32, f32) -> [f32; 4]) -> Image {
    let size = size.clamp(1, super::MAX_SIDE);
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let c = colour(x as f32 / size as f32, y as f32 / size as f32);
            rgba.extend(c.map(|v| v.clamp(0.0, 255.0).round() as u8));
        }
    }
    // The side is clamped above, so dimensions and data always match.
    Image::new(size, size, rgba).expect("clamped square image is valid")
}

/// Moves `from` towards `to` by `t` (0..1).
fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// A tileable concrete wall texture.
#[must_use]
pub fn concrete(size: u32) -> Image {
    pattern(size, |u, v| {
        let grey = CONCRETE_BASE + (fractal(u, v, CONCRETE_SEED) - 0.5) * 2.0 * CONCRETE_RANGE;
        [grey, grey, grey, OPAQUE]
    })
}

/// A tileable tyre wall texture: rows of black tyres, rounded top to bottom.
#[must_use]
pub fn tyres(size: u32) -> Image {
    pattern(size, |u, v| {
        // Each row is lightest in the middle (the tread's curve) and dark at the seams.
        let row = (v * TYRE_ROWS).fract();
        let round = (row * std::f32::consts::PI).sin();
        let grain = fractal(u, v, TYRE_SEED) * 0.3;
        let grey = mix(TYRE_GREYS.0, TYRE_GREYS.1, round * (0.7 + grain));
        [grey, grey, grey, OPAQUE]
    })
}

/// A tileable Armco texture: a ridged steel rail along the top and one post per
/// repeat below it, clear elsewhere.
#[must_use]
pub fn armco(size: u32) -> Image {
    pattern(size, |u, v| {
        if v < RAIL_SHARE {
            // The W profile: light ridges and darker grooves along the rail.
            let ridge = (v / RAIL_SHARE * RAIL_RIDGES * std::f32::consts::PI)
                .sin()
                .abs();
            let grey = mix(RAIL_GREYS.0, RAIL_GREYS.1, ridge);
            [grey, grey, grey, OPAQUE]
        } else if u < POST_SHARE {
            let [r, g, b] = POST_COLOUR;
            [r, g, b, OPAQUE]
        } else {
            [0.0, 0.0, 0.0, CLEAR]
        }
    })
}

/// A tileable catch fence texture: diamond wire mesh, a post per repeat and a top
/// rail, clear between the wires.
#[must_use]
pub fn fence(size: u32) -> Image {
    pattern(size, |u, v| {
        // Two sets of diagonal wires make the diamonds.
        let wire = |t: f32| {
            let f = (t * MESH_CELLS).rem_euclid(1.0);
            f < WIRE_SHARE
        };
        let solid = v < FENCE_RAIL_SHARE || u < POST_SHARE;
        if solid || wire(u + v) || wire(u - v) {
            let [r, g, b] = if solid { POST_COLOUR } else { WIRE_COLOUR };
            [r, g, b, OPAQUE]
        } else {
            [0.0, 0.0, 0.0, CLEAR]
        }
    })
}

#[cfg(test)]
mod tests;
