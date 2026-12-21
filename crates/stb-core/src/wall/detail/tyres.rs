//! The tyre wall: rows of tyre stacks, four or five tyres tall, behind a sheet of thick
//! black urethane bolted along its face.

use super::builder::{Corner, Piece};
use super::frame::{Frame, frame_at, length_m};
use super::shapes::{solid, sweep};
use crate::math::{UP, Vec3};

/// How wide a tyre is across its tread, metres (a stack's diameter).
const TYRE_DIAMETER_M: f64 = 0.62;
/// How tall one tyre is, metres.
const TYRE_HEIGHT_M: f64 = 0.22;
/// Share of its radius a tyre narrows to at its top and bottom edge.
const TYRE_ROUNDING: f64 = 0.9;
/// Sides of a stack's round.
const STACK_SIDES: usize = 8;
/// How thick the urethane sheet is, metres.
const SHEET_M: f64 = 0.04;
/// Metres between bolts along the sheet, and how many rows of them.
const BOLT_PITCH_M: f64 = 0.5;
/// Bolt rows down the sheet.
const BOLT_ROWS: usize = 3;
/// A bolt head's size, and how far it stands out of the sheet, metres.
const BOLT_SIZE_M: f64 = 0.05;
/// How far a bolt head stands from the sheet, metres.
const BOLT_PROUD_M: f64 = 0.012;
/// Where the tyre texture's sheet band and tyre band are, as v.
const SHEET_V: f64 = 0.25;
/// Where a bolt head's texture is: still in the side band, below the sheet's own v, so
/// Track Polish can tell the bolts from the sheet and make them steel.
const BOLT_V: f64 = 0.45;
/// The tyre band's v.
const RUBBER_V: f64 = 0.75;
/// Metres of wall per texture repeat.
const TILE_M: f64 = crate::wall::TYRE_TILE_M;
/// Most tyres a stack may have.
const MAX_STACK: usize = 6;

/// Texture position on the sheet: along the wall and a share of its side band's height.
fn sheet_uv(along_m: f64, _point: (f64, f64)) -> (f64, f64) {
    (along_m / TILE_M, SHEET_V)
}

/// Texture position on a bolt head: along the wall, in the bolts' own part of the side band.
fn bolt_uv(along_m: f64, _point: (f64, f64)) -> (f64, f64) {
    (along_m / TILE_M, BOLT_V)
}

/// How many tyres a stack `height_m` tall has.
fn stack_count(height_m: f64) -> usize {
    ((height_m / TYRE_HEIGHT_M).round() as usize).clamp(1, MAX_STACK)
}

/// The sheet's pieces: a plate over each section pair and the bolt heads on it.
fn sheet(frames: &[Frame]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for pair in frames.windows(2) {
        let profile = [
            (0.0, 0.0),
            (0.0, f64::INFINITY),
            (SHEET_M, f64::INFINITY),
            (SHEET_M, 0.0),
            (0.0, 0.0),
        ];
        pieces.push(sweep(&pair[0], &pair[1], &profile, &sheet_uv));
    }
    pieces.extend(bolts(frames));
    pieces
}

/// The bolt heads: rows of small blocks standing proud of the sheet's face.
fn bolts(frames: &[Frame]) -> Vec<Piece> {
    let total = length_m(frames);
    let height = frames.first().map_or(0.0, |f| f.top.y - f.foot_y);
    let half = BOLT_SIZE_M / 2.0;
    let mut pieces = Vec::new();
    for k in 1.. {
        let s = f64::from(k) * BOLT_PITCH_M;
        if s + half > total {
            break;
        }
        let (a, _) = frame_at(frames, s - half);
        let (b, _) = frame_at(frames, s + half);
        for row in 0..BOLT_ROWS {
            let at = (row as f64 + 0.5) * height / BOLT_ROWS as f64;
            pieces.push(solid(
                &a,
                &b,
                (-BOLT_PROUD_M, 0.0),
                (at - half, at + half),
                &bolt_uv,
            ));
        }
    }
    pieces
}

/// How much of a tyre stack shows, so how much is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Exposure {
    /// Only the top tyre and its top: the sheet and the neighbours hide the rest.
    Top,
    /// Every tyre all round: a row's end, where the sides show.
    Full,
    /// Every tyre on the side facing this level unit vector: the wall's back row,
    /// seen from behind the wall.
    Facing(Vec3),
}

/// The rings up a stack's drawn tyres as (height, radius): the first drawn tyre's foot,
/// then each one's full middle and narrow top (one tyre's top is the next one's foot, so
/// it is kept once). `first` is the lowest tyre drawn.
fn rings(first: usize, count: usize, tyre_m: f64) -> Vec<(f64, f64)> {
    let radius = TYRE_DIAMETER_M / 2.0;
    let mut rings = vec![(first as f64 * tyre_m, radius * TYRE_ROUNDING)];
    for t in first..count {
        let y = t as f64 * tyre_m;
        rings.extend([
            (y + tyre_m / 2.0, radius),
            (y + tyre_m, radius * TYRE_ROUNDING),
        ]);
    }
    rings
}

/// A stack of `count` tyres standing at `base`, each `tyre_m` tall. Only what shows is
/// drawn, as `exposure` says: the sheet hides the sides and the neighbours hide each
/// other, so most stacks are their top tyre and its top.
fn stack(base: Vec3, (count, tyre_m): (usize, f64), along_m: f64, exposure: Exposure) -> Piece {
    let mut piece = Piece::default();
    // Step 1: the rings, from the first drawn tyre up.
    let first = if exposure == Exposure::Top {
        count - 1
    } else {
        0
    };
    let rings = rings(first, count, tyre_m);
    // Step 2: a strip of quads between each pair of rings.
    let point = |ring: (f64, f64), side: usize| {
        let angle = side as f64 / STACK_SIDES as f64 * std::f64::consts::TAU;
        let (sin, cos) = angle.sin_cos();
        Corner {
            at: base + Vec3::new(cos * ring.1, ring.0, sin * ring.1),
            uv: (along_m / TILE_M + side as f64 * 0.01, RUBBER_V),
        }
    };
    for pair in rings.windows(2) {
        for side in 0..STACK_SIDES {
            let mid = (side as f64 + 0.5) / STACK_SIDES as f64 * std::f64::consts::TAU;
            let normal = Vec3::new(mid.cos(), 0.0, mid.sin());
            // A facing stack draws only the sides that look the way it faces.
            if matches!(exposure, Exposure::Facing(toward) if normal.dot(toward) <= 0.0) {
                continue;
            }
            piece.quad(
                [
                    point(pair[0], side),
                    point(pair[0], side + 1),
                    point(pair[1], side),
                    point(pair[1], side + 1),
                ],
                normal,
                UP,
            );
        }
    }
    // Step 3: the top, seen from above.
    let top = *rings.last().unwrap_or(&(0.0, TYRE_DIAMETER_M / 2.0));
    let centre = Corner {
        at: base + Vec3::new(0.0, top.0, 0.0),
        uv: (along_m / TILE_M, RUBBER_V),
    };
    for side in 0..STACK_SIDES {
        piece.triangle(
            [centre, point(top, side), point(top, side + 1)],
            UP,
            Vec3::new(1.0, 0.0, 0.0),
        );
    }
    piece
}

/// The pieces of a tyre wall over `frames`: the sheet, then the stacks in rows behind
/// it, every other row shifted half a tyre.
pub(super) fn pieces(frames: &[Frame], height_m: f64, ground: &dyn Fn(Vec3) -> f64) -> Vec<Piece> {
    let mut pieces = sheet(frames);
    let total = length_m(frames);
    let width = frames.first().map_or(0.0, |f| f.width_m);
    let rows = (((width - SHEET_M) / TYRE_DIAMETER_M).floor() as usize).max(1);
    let count = stack_count(height_m);
    for row in 0..rows {
        let out = SHEET_M + TYRE_DIAMETER_M * (row as f64 + 0.5);
        let shift = if row % 2 == 1 { 0.5 } else { 0.0 };
        for k in 0.. {
            let s = (f64::from(k) + 0.5 + shift) * TYRE_DIAMETER_M;
            if s + TYRE_DIAMETER_M / 2.0 > total {
                break;
            }
            let (frame, _) = frame_at(frames, s);
            let spot = frame.at(out, 0.0);
            let base = Vec3::new(spot.x, ground(spot), spot.z);
            // A row's two end stacks show their sides, and the back row its back.
            let end = k == 0 || s + 1.5 * TYRE_DIAMETER_M > total;
            let exposure = if end {
                Exposure::Full
            } else if row + 1 == rows {
                Exposure::Facing(frame.across)
            } else {
                Exposure::Top
            };
            pieces.push(stack(base, (count, height_m / count as f64), s, exposure));
        }
    }
    pieces
}

#[cfg(test)]
mod tests;
