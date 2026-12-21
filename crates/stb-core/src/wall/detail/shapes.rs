//! The two shapes the detailed walls are made of: a profile swept between two frames
//! and a block standing between two frames.

use super::builder::{Corner, Piece};
use super::frame::Frame;
use crate::math::{UP, Vec3};

/// Stands in for "down to the foot" when working out a segment's slope, metres.
const FOOT_PROXY_M: f64 = 100.0;

/// A function giving the texture position of a point: its distance along the wall and
/// its (out, drop) in the frame.
pub(super) type UvFn<'a> = &'a dyn Fn(f64, (f64, f64)) -> (f64, f64);

/// The level unit vector the wall runs in from `a` to `b`.
fn run(a: &Frame, b: &Frame) -> Vec3 {
    Vec3::new(b.top.x - a.top.x, 0.0, b.top.z - a.top.z).normalized()
}

/// The corner of `frame` at (out, drop), textured by `uv`.
fn corner(frame: &Frame, point: (f64, f64), uv: UvFn) -> Corner {
    Corner {
        at: frame.at(point.0, point.1),
        uv: uv(frame.along_m, point),
    }
}

/// `profile` (points of (out, drop), read so that each segment faces to its left, as
/// walking down the road-facing face faces the road) swept from frame `a` to frame `b`.
pub(super) fn sweep(a: &Frame, b: &Frame, profile: &[(f64, f64)], uv: UvFn) -> Piece {
    let mut piece = Piece::default();
    let tangent = run(a, b);
    for pair in profile.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        // The segment's normal in (across, up): its direction turned a quarter.
        let drop = |d: f64| if d.is_finite() { d } else { FOOT_PROXY_M };
        let (across, up) = (-(drop(q.1) - drop(p.1)), -(q.0 - p.0));
        let normal = (a.across * across + UP * up).normalized();
        piece.quad(
            [
                corner(a, p, uv),
                corner(a, q, uv),
                corner(b, p, uv),
                corner(b, q, uv),
            ],
            normal,
            tangent,
        );
    }
    piece
}

/// A block between frames `a` and `b`, from `out.0` to `out.1` across and `drop.0` to
/// `drop.1` down: its road face, far face, top and two ends (no underside).
pub(super) fn solid(a: &Frame, b: &Frame, out: (f64, f64), drop: (f64, f64), uv: UvFn) -> Piece {
    let mut piece = Piece::default();
    let (along, across) = (run(a, b), a.across);
    let c = |f: &Frame, o: f64, d: f64| corner(f, (o, d), uv);
    // Road face, far face, top: along the block.
    for (o, normal) in [(out.0, across * -1.0), (out.1, across)] {
        piece.quad(
            [
                c(a, o, drop.0),
                c(a, o, drop.1),
                c(b, o, drop.0),
                c(b, o, drop.1),
            ],
            normal,
            along,
        );
    }
    piece.quad(
        [
            c(a, out.0, drop.0),
            c(a, out.1, drop.0),
            c(b, out.0, drop.0),
            c(b, out.1, drop.0),
        ],
        UP,
        along,
    );
    // The two ends: across the block.
    for (f, normal) in [(a, along * -1.0), (b, along)] {
        piece.quad(
            [
                c(f, out.0, drop.0),
                c(f, out.1, drop.0),
                c(f, out.0, drop.1),
                c(f, out.1, drop.1),
            ],
            normal,
            across,
        );
    }
    piece
}

#[cfg(test)]
mod tests;
