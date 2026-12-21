//! Procedural wall, barrier and fence textures (T-022), so walls need no art assets.
//!
//! Each texture covers one repeat of wall (`WallKind::tile_m`) along and up, and tiles
//! both ways. The Armco and catch fence textures have see-through parts (alpha 0)
//! and are drawn with an alpha-tested material. Output is deterministic.

use super::Image;
use super::procedural::fractal;
use crate::wall::{ARMCO_POST_SPACING_M, TYRE_TILE_M as TYRE_WALL_TILE_M};

/// Concrete's base grey and how far noise moves it, 0 to 255.
const CONCRETE_BASE: f32 = 168.0;
/// Concrete grey swing from noise.
const CONCRETE_RANGE: f32 = 26.0;
/// Noise seed of the concrete texture (past the surface textures' seeds).
const CONCRETE_SEED: u32 = 11;
/// Metres of wall along one tyre wall repeat (two sheet panels).
const TYRE_TILE_M: f32 = TYRE_WALL_TILE_M as f32;
/// Share of the tyre wall texture's height holding the sides (the rest is the top).
const SIDE_BAND: f32 = 0.5;
/// Metres across the top band: four rows of tyres (the tyre wall's thickness).
const TOP_DEPTH_M: f32 = 2.0;
/// Metres up the side band, for sizing bolts: the tyre wall's default height.
const SIDE_HEIGHT_M: f32 = 1.2;
/// Metres between the centres of tyre rows across the wall.
const TYRE_ROW_PITCH_M: f32 = 0.5;
/// Metres between tyre centres along a row (six to a repeat).
const TYRE_PITCH_M: f32 = 0.6667;
/// A tyre's radius, metres.
const TYRE_RADIUS_M: f32 = 0.3;
/// Share of a tyre's radius that is its hole, dark and deep.
const TYRE_HOLE_SHARE: f32 = 0.45;
/// Darkest and lightest rubber grey across one tyre's tread.
const TYRE_GREYS: (f32, f32) = (14.0, 46.0);
/// Grey in the hole and in the gaps between tyres.
const TYRE_SHADOW: f32 = 5.0;
/// Noise seed of the tyre texture.
const TYRE_SEED: u32 = 12;
/// Urethane sheet's base grey and how far noise moves it.
const SHEET_GREY: (f32, f32) = (26.0, 6.0);
/// Metres between the seams of the sheet panels.
const PANEL_M: f32 = 2.0;
/// Width of a panel seam, metres, and its grey.
const SEAM: (f32, f32) = (0.03, 8.0);
/// Metres along a panel where its bolts sit.
const BOLT_AT_M: [f32; 3] = [0.3, 1.0, 1.7];
/// Share of the side band's height at which each row of bolts sits.
const BOLT_ROWS: [f32; 3] = [0.2, 0.5, 0.8];
/// A bolt head's radius, metres, and its grey.
const BOLT: (f32, f32) = (0.035, 120.0);
/// Metres between Armco posts, which is one texture repeat.
const ARMCO_TILE_M: f32 = ARMCO_POST_SPACING_M as f32;
/// Height of one Armco rail section, metres.
const RAIL_M: f32 = 0.25;
/// Rail sections stacked from the top.
const RAIL_COUNT: f32 = 3.0;
/// Ribs across one rail section (a W profile has two humps).
const RAIL_RIBS: f32 = 2.0;
/// Galvanised steel's base grey and how far the ribs move it.
const RAIL_GREY: (f32, f32) = (132.0, 45.0);
/// Share of a rail section, at its lower edge, in shadow under the section above.
const RAIL_LAP_SHARE: f32 = 0.07;
/// Brightness kept in that shadow.
const RAIL_LAP_DARKEN: f32 = 0.55;
/// Galvanised steel's tint: slightly blue, as each channel's multiplier.
const STEEL_TINT: [f32; 3] = [0.97, 1.0, 1.03];
/// How far the steel's spangle noise moves its grey.
const STEEL_NOISE: f32 = 14.0;
/// Noise seed of the Armco texture.
const STEEL_SEED: u32 = 13;
/// Width of a post, metres, and of the splice plate bolting rails to it.
const POST_M: f32 = 0.1;
/// Width of the splice plate over the rails, metres.
const PLATE_M: f32 = 0.16;
/// Radius of a splice bolt, metres.
const SPLICE_BOLT_M: f32 = 0.025;
/// Post colour (R, G, B): dark galvanised steel.
const POST_COLOUR: [f32; 3] = [88.0, 92.0, 96.0];
/// The share of the texture's width a catch fence post covers.
const FENCE_POST_SHARE: f32 = 0.05;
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
pub(super) fn pattern(size: u32, colour: impl Fn(f32, f32) -> [f32; 4]) -> Image {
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

/// Darkens or lightens `grey` by `noise`'s share of `range` (noise 0..1).
pub(super) fn grain(grey: f32, noise: f32, range: f32) -> f32 {
    grey + (noise - 0.5) * 2.0 * range
}

/// The urethane sheet on a tyre wall's sides at (`along_m` along the repeat, `down`
/// the side band, 0 at the top and 1 at the foot): near-black, with a seam between
/// panels and bolts in rows.
fn sheet(along_m: f32, down: f32, noise: f32) -> f32 {
    let mut grey = grain(SHEET_GREY.0, noise, SHEET_GREY.1);
    // The seam where two panels meet.
    let in_panel = along_m.rem_euclid(PANEL_M);
    if in_panel < SEAM.0 || in_panel > PANEL_M - SEAM.0 {
        grey = SEAM.1;
    }
    // A bolt head, round in metres whatever the wall's height.
    for at in BOLT_AT_M {
        for row in BOLT_ROWS {
            let d_u = in_panel - at;
            let d_v = (down - row) * SIDE_HEIGHT_M;
            if d_u.hypot(d_v) < BOLT.0 {
                grey = BOLT.1;
            }
        }
    }
    grey
}

/// The tyres seen from above at (`along_m` along the repeat, `across_m` from the far
/// edge): rows of round tyres, each with a dark hole, every other row shifted half a
/// tyre so they nest.
fn tyres_from_above(along_m: f32, across_m: f32, noise: f32) -> f32 {
    // Distance to the nearest tyre centre: this row's and its neighbours', since a
    // tyre is wider than a row and nests into the rows beside it.
    let row = (across_m / TYRE_ROW_PITCH_M).floor();
    let radius = [-1.0_f32, 0.0, 1.0]
        .into_iter()
        .map(|d| {
            let r = row + d;
            let shift = if r.rem_euclid(2.0) == 0.0 { 0.0 } else { 0.5 };
            let d_u = ((along_m / TYRE_PITCH_M - shift).rem_euclid(1.0) - 0.5) * TYRE_PITCH_M;
            let d_v = across_m - (r + 0.5) * TYRE_ROW_PITCH_M;
            d_u.hypot(d_v) / TYRE_RADIUS_M
        })
        .fold(f32::MAX, f32::min);
    if (TYRE_HOLE_SHARE..1.0).contains(&radius) {
        // The tread is lightest halfway between hole and rim.
        let across = (radius - TYRE_HOLE_SHARE) / (1.0 - TYRE_HOLE_SHARE);
        let round = (across * std::f32::consts::PI).sin();
        mix(TYRE_GREYS.0, TYRE_GREYS.1, round * (0.7 + noise * 0.3))
    } else {
        // Gap between tyres, or the hole through one.
        TYRE_SHADOW
    }
}

/// A tileable tyre wall texture, in two bands: the top half is the wall's sides, black
/// urethane sheet bolted to the tyres in panels; the bottom half is the top, the
/// stacks' tyres seen from above. The wall's mesh maps its faces into the bands.
#[must_use]
pub fn tyres(size: u32) -> Image {
    pattern(size, |u, v| {
        let noise = fractal(u, v, TYRE_SEED);
        let along_m = u * TYRE_TILE_M;
        let grey = if v < SIDE_BAND {
            sheet(along_m, v / SIDE_BAND, noise)
        } else {
            tyres_from_above(
                along_m,
                (v - SIDE_BAND) / (1.0 - SIDE_BAND) * TOP_DEPTH_M,
                noise,
            )
        };
        [grey, grey, grey, OPAQUE]
    })
}

/// A tileable Armco texture, one repeat per post spacing (10 ft): bare galvanised steel
/// in three stacked ribbed rail sections from the top, each lapping the one above,
/// bolted to a post at the repeat's start. Below the lowest rail only the post shows.
#[must_use]
pub fn armco(size: u32) -> Image {
    pattern(size, |u, v| {
        let (along_m, down_m) = (u * ARMCO_TILE_M, v * ARMCO_TILE_M);
        let rails_m = RAIL_M * RAIL_COUNT;
        let noise = fractal(u, v, STEEL_SEED);
        let steel = |grey: f32| STEEL_TINT.map(|t| grey * t);
        let [r, g, b] = if down_m < rails_m {
            // Light ribs and dark grooves, and a shadow where each lap meets the next.
            let t = (down_m / RAIL_M).fract();
            let rib = (t * RAIL_RIBS * std::f32::consts::TAU).sin();
            let lap = if t > 1.0 - RAIL_LAP_SHARE {
                RAIL_LAP_DARKEN
            } else {
                1.0
            };
            let grey = grain(RAIL_GREY.0 + rib * RAIL_GREY.1, noise, STEEL_NOISE) * lap;
            // The post's splice plate over the rails, with a bolt in each section.
            let bolt = (along_m - PLATE_M / 2.0).hypot((t - 0.5) * RAIL_M) < SPLICE_BOLT_M;
            let plate = along_m < PLATE_M;
            if bolt {
                steel(RAIL_GREY.0 + RAIL_GREY.1)
            } else if plate {
                steel(grey * 0.8)
            } else {
                steel(grey)
            }
        } else if along_m < POST_M {
            POST_COLOUR
        } else {
            return [0.0, 0.0, 0.0, CLEAR];
        };
        [r, g, b, OPAQUE]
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
        let solid = v < FENCE_RAIL_SHARE || u < FENCE_POST_SHARE;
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
