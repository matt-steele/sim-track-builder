//! The pit lane's paint in world space (T-136): thin quads lying on the lane's surface
//! for the hot pit lane line, the secondary lane line and each pit box's outline. The
//! export turns them into visual-only meshes and the 3D preview draws the same quads.

use super::box_layout::column_share;
use super::markings::{LIMIT_LINE_LENGTH_M, PitMarkings};
use super::shape::{PitPart, PitShape};
use super::spec::PitLaneSpec;
use crate::math::{UP, Vec3};
use crate::track::{Centreline, Frame};

/// How far paint lies above the lane's surface, metres: enough to win the depth test
/// without a step a car could feel (paint has no collision).
pub const PAINT_LIFT_M: f64 = 0.015;

/// The colour of a stretch of paint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Paint {
    /// The hot pit lane's line.
    Yellow,
    /// The secondary lane's line and the pit box outlines.
    White,
}

impl Paint {
    /// Every colour, in the order their materials are written.
    pub const ALL: [Self; 2] = [Self::Yellow, Self::White];

    /// The colour's lower-case name, used in material, texture and preview part names.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Yellow => "yellow",
            Self::White => "white",
        }
    }
}

/// One painted quad: four corners in order round it.
pub type PaintQuad = [Vec3; 4];

/// All the paint on a pit lane, by colour.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PitPaint {
    /// The yellow quads.
    pub yellow: Vec<PaintQuad>,
    /// The white quads.
    pub white: Vec<PaintQuad>,
}

impl PitPaint {
    /// The quads of colour `paint`.
    #[must_use]
    pub fn of(&self, paint: Paint) -> &[PaintQuad] {
        match paint {
            Paint::Yellow => &self.yellow,
            Paint::White => &self.white,
        }
    }

    /// True when there is no paint at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.yellow.is_empty() && self.white.is_empty()
    }
}

/// The point `lateral` metres left of `frame`'s centre, on the surface and lifted for paint.
fn on_surface(frame: &Frame, lateral: f64) -> Vec3 {
    frame.ground_point(lateral) + UP * PAINT_LIFT_M
}

/// A quad between two frames: from `lateral_a` to `lateral_b` across the lane at `from`,
/// and the same laterals at `to`.
fn between(from: &Frame, to: &Frame, (lateral_a, lateral_b): (f64, f64)) -> PaintQuad {
    [
        on_surface(from, lateral_a),
        on_surface(from, lateral_b),
        on_surface(to, lateral_b),
        on_surface(to, lateral_a),
    ]
}

/// The quads of a line along the body at `from_edge_m` from the lane's edge on the track
/// side, `line_m` wide, one per pair of body rows. `garage` is the garage side's sign
/// (positive left), so the track side is the opposite one. A line that would leave the
/// lane paints nothing.
fn lane_line(
    shape: &PitShape,
    lane: &Centreline,
    garage: f64,
    (from_edge_m, line_m): (f64, f64),
) -> Vec<PaintQuad> {
    let frames = lane.frames();
    let body: Vec<usize> = (0..frames.len().min(shape.samples.len()))
        .filter(|&i| shape.samples[i].part == PitPart::Body)
        .collect();
    // The line sits `from_edge_m` in from the track-side edge: lateral `garage * (x - half)`.
    let lateral = |f: &Frame| garage * (from_edge_m - f.half_width_left);
    let inside = |f: &Frame| from_edge_m + line_m / 2.0 < 2.0 * f.half_width_left;
    body.windows(2)
        .filter(|w| w[1] == w[0] + 1 && inside(&frames[w[0]]) && inside(&frames[w[1]]))
        .map(|w| {
            let (a, b) = (&frames[w[0]], &frames[w[1]]);
            // The quad spans the line's width at each end, at that row's own lateral.
            [
                on_surface(a, lateral(a) + line_m / 2.0),
                on_surface(a, lateral(a) - line_m / 2.0),
                on_surface(b, lateral(b) - line_m / 2.0),
                on_surface(b, lateral(b) + line_m / 2.0),
            ]
        })
        .collect()
}

/// The stripe across the whole lane at distance `s`, `length_m` along it: the line that
/// marks an end of the speed limit zone. Each end of the stripe takes its own frame's
/// width, so it spans the lane edge to edge.
fn cross_line(lane: &Centreline, s: f64, length_m: f64) -> PaintQuad {
    let (back, front) = (
        lane.sample_at(s - length_m / 2.0),
        lane.sample_at(s + length_m / 2.0),
    );
    [
        on_surface(&back, back.half_width_left),
        on_surface(&back, -back.half_width_right),
        on_surface(&front, -front.half_width_right),
        on_surface(&front, front.half_width_left),
    ]
}

/// The four quads outlining the pit box at distance `s` along the lane: a stripe down each
/// long side and one across each end, `line_m` wide, the box `length_m` along the lane by
/// `width_m` across, centred on the car's spot `across_m` left of the lane's centre.
fn box_outline(
    lane: &Centreline,
    s: f64,
    across_m: f64,
    (length_m, width_m, line_m): (f64, f64, f64),
) -> Vec<PaintQuad> {
    let (half_l, half_w, half_line) = (length_m / 2.0, width_m / 2.0, line_m / 2.0);
    let at = |along: f64| lane.sample_at(s + along);
    let (start, end) = (at(-half_l), at(half_l));
    // The two long sides run the box's length at the box's two edges.
    let side = |edge: f64| {
        between(
            &start,
            &end,
            (across_m + edge - half_line, across_m + edge + half_line),
        )
    };
    // Each end stripe spans the box's width (plus a stripe's) at its end, `line_m` thick.
    let (outer, inner) = (across_m - half_w - half_line, across_m + half_w + half_line);
    let cap = |along: f64| {
        between(
            &at(along - half_line),
            &at(along + half_line),
            (outer, inner),
        )
    };
    vec![side(-half_w), side(half_w), cap(-half_l), cap(half_l)]
}

/// The paint for `spec`'s markings on the built lane `shape`, laid on the exported lane
/// `lane` (its frames are the shape's samples, so rows match), with the hot pit lane line
/// yellow and everything else white. Empty when nothing is painted.
#[must_use]
pub fn pit_paint(spec: &PitLaneSpec, shape: &PitShape, lane: &Centreline) -> PitPaint {
    let m: &PitMarkings = &spec.markings;
    let mut paint = PitPaint::default();
    if !m.is_painted() {
        return paint;
    }
    let garage = spec.boxes.side.sign();
    // The hot pit lane ends where its yellow line is; the secondary lane's white line follows.
    if m.hot_lane_m > 0.0 {
        paint.yellow = lane_line(shape, lane, garage, (m.hot_lane_m, m.line_width_m));
    }
    if m.secondary_lane_m > 0.0 {
        let from_edge = m.hot_lane_m + m.secondary_lane_m;
        paint
            .white
            .extend(lane_line(shape, lane, garage, (from_edge, m.line_width_m)));
    }
    if m.has_box_outlines() {
        for b in &shape.boxes {
            let half = shape.sample_at(b.s).half_width;
            let across = garage * half * column_share(0);
            paint.white.extend(box_outline(
                lane,
                b.s,
                across,
                (m.box_length_m, m.box_width_m, m.line_width_m),
            ));
        }
    }
    // A white line across the lane at each end of the speed limit zone (T-283). It is
    // measured along the built lane, so it follows edits and a reversed track.
    let (from_s, to_s) = shape.limiter;
    paint
        .white
        .extend([from_s, to_s].map(|s| cross_line(lane, s, LIMIT_LINE_LENGTH_M)));
    paint
}

#[cfg(test)]
mod tests;
