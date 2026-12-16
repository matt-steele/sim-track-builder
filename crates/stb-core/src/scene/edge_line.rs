//! The white edge line (T-231): the 5 inch (127 mm) line painted along each edge of
//! the racing surface that every competition circuit has, between the asphalt and the
//! kerb or the verge beyond. It is visual-only paint, built as thin quads lying on the
//! road's edge (the road itself keeps its full width), and a track may leave it off,
//! as some club circuits do.

use super::SceneSpec;
use crate::math::{UP, Vec3};
use crate::pit::{PAINT_LIFT_M, PaintQuad, PitPaint};
use crate::track::{Centreline, Frame};

/// Width of the line, metres: 5 inches.
pub const EDGE_LINE_WIDTH_M: f64 = 0.127;

/// The point `lateral` metres from `frame`'s centre on the road's surface, lifted for paint.
fn on_surface(frame: &Frame, lateral: f64) -> Vec3 {
    frame.ground_point(lateral) + UP * PAINT_LIFT_M
}

/// The quad of one edge line between frames `from` and `to` on the left (`side` 1) or
/// the right (`side` -1): its outer side is the road's edge and its inner side
/// [`EDGE_LINE_WIDTH_M`] in from it.
fn quad(from: &Frame, to: &Frame, side: f64) -> PaintQuad {
    // Step 1: the line's laterals at a frame: the edge and one line's width inside it.
    let laterals = |f: &Frame| {
        let edge = side
            * if side > 0.0 {
                f.half_width_left
            } else {
                f.half_width_right
            };
        (edge, edge - side * EDGE_LINE_WIDTH_M)
    };
    let ((from_edge, from_in), (to_edge, to_in)) = (laterals(from), laterals(to));
    // Step 2: round the quad, across at `from` then back across at `to`.
    [
        on_surface(from, from_edge),
        on_surface(from, from_in),
        on_surface(to, to_in),
        on_surface(to, to_edge),
    ]
}

/// The white quads of the edge line along both sides of `line`, one per pair of
/// neighbouring rows (the last joins the first on a closed lap, not on an open road).
#[must_use]
pub fn edge_line_quads(line: &Centreline) -> Vec<PaintQuad> {
    edge_line_quads_along(line.frames(), line.is_open())
}

/// [`edge_line_quads`] for road rows `frames` that are `open` or close into a lap: what
/// the 3D preview has, which keeps frames rather than a [`Centreline`].
#[must_use]
pub fn edge_line_quads_along(frames: &[Frame], open: bool) -> Vec<PaintQuad> {
    // Step 1: the pairs of neighbouring rows to join.
    let pairs = if open {
        frames.len().saturating_sub(1)
    } else {
        frames.len()
    };
    // Step 2: a quad on each side for each pair, the last row's neighbour wrapping to the first.
    let mut quads = Vec::with_capacity(pairs * 2);
    for (i, from) in frames.iter().enumerate().take(pairs) {
        let to = &frames[(i + 1) % frames.len()];
        quads.push(quad(from, to, 1.0));
        quads.push(quad(from, to, -1.0));
    }
    quads
}

/// All the paint a scene draws: the pit lane's, with the edge line added to the white
/// when the spec asks for it.
#[must_use]
pub(super) fn scene_paint(line: &Centreline, spec: &SceneSpec) -> PitPaint {
    // Step 1: the pit lane's paint, if there is a lane.
    let mut paint = spec
        .pit
        .as_ref()
        .map(|p| p.paint.clone())
        .unwrap_or_default();
    // Step 2: the edge line, if wanted.
    if spec.edge_lines {
        paint.white.extend(edge_line_quads(line));
    }
    paint
}

#[cfg(test)]
mod tests;
