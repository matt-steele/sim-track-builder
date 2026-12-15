//! Preview geometry for the top-down view, in map coordinates: metres with x east
//! and y south, so Godot's 2D canvas (y down) draws it as seen from above with north up.
//! Edges, one element's edges for the selection highlight, the open ends for the
//! add buttons, the seams for insert buttons, and picking an element by position.

use stb_core::layout::{LayoutSample, Pose};

use super::Session;

/// UI index of the centre line.
pub const EDGE_CENTRE: i64 = 0;
/// UI index of the left edge.
pub const EDGE_LEFT: i64 = 1;
/// UI index of the right edge.
pub const EDGE_RIGHT: i64 = 2;
/// A click this far outside the road still picks it, metres.
const PICK_MARGIN_M: f64 = 2.0;

/// Which edge of the road a preview line follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// The middle of the road.
    Centre,
    /// The edge on the driver's left.
    Left,
    /// The edge on the driver's right.
    Right,
}

impl Edge {
    /// The edge for the index the UI passes.
    ///
    /// # Errors
    /// A message for any other number.
    pub fn from_index(index: i64) -> Result<Self, String> {
        match index {
            EDGE_CENTRE => Ok(Self::Centre),
            EDGE_LEFT => Ok(Self::Left),
            EDGE_RIGHT => Ok(Self::Right),
            other => Err(format!("unknown edge {other}")),
        }
    }

    /// The signed offset from the centre toward the left, as a multiple of the half width.
    fn side(self) -> f64 {
        match self {
            Self::Centre => 0.0,
            Self::Left => 1.0,
            Self::Right => -1.0,
        }
    }
}

/// An open end of the layout, where an add button sits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndMarker {
    /// Map position of the end's centre, metres.
    pub at: [f32; 2],
    /// Unit direction pointing away from the layout, in map coordinates.
    pub outward: [f32; 2],
}

/// A plan pose's position in map coordinates.
fn map_point(x: f64, y: f64) -> [f32; 2] {
    [x as f32, -y as f32]
}

/// The point on `edge` beside a sample, in map coordinates.
fn edge_point(sample: &LayoutSample, edge: Edge) -> [f32; 2] {
    // The left normal of heading h (counter-clockwise from east, y north) is (-sin h, cos h).
    let (sin, cos) = sample.pose.heading.sin_cos();
    let offset = edge.side() * sample.half_width;
    map_point(sample.pose.x - sin * offset, sample.pose.y + cos * offset)
}

/// A heading as a unit vector in map coordinates, reversed when `back` is true.
fn direction(pose: Pose, back: bool) -> [f32; 2] {
    let flip = if back { -1.0 } else { 1.0 };
    let (sin, cos) = pose.heading.sin_cos();
    [(flip * cos) as f32, (-flip * sin) as f32]
}

impl Session {
    /// Points along `edge` for the whole layout, in driving order.
    #[must_use]
    pub fn edge(&self, edge: Edge) -> Vec<[f32; 2]> {
        self.editor()
            .layout()
            .samples
            .iter()
            .map(|s| edge_point(s, edge))
            .collect()
    }

    /// Points along `edge` for one element, including the sample where the next begins.
    #[must_use]
    pub fn element_edge(&self, index: usize, edge: Edge) -> Vec<[f32; 2]> {
        let samples = &self.editor().layout().samples;
        let Some(first) = samples.iter().position(|s| s.element == index) else {
            return Vec::new();
        };
        let count = samples[first..]
            .iter()
            .take_while(|s| s.element == index)
            .count();
        let end = (first + count + 1).min(samples.len());
        samples[first..end]
            .iter()
            .map(|s| edge_point(s, edge))
            .collect()
    }

    /// The element under map point `(x, y)`, or `None` off the road.
    #[must_use]
    pub fn pick(&self, x: f64, y: f64) -> Option<usize> {
        // The nearest centreline sample wins, if the point is within its half width plus a margin.
        let (plan_x, plan_y) = (x, -y);
        let distance = |s: &LayoutSample| (s.pose.x - plan_x).hypot(s.pose.y - plan_y);
        let nearest = self
            .editor()
            .layout()
            .samples
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
        (distance(nearest) <= nearest.half_width + PICK_MARGIN_M).then_some(nearest.element)
    }

    /// The layout's two ends: the start (pointing backwards) and the finish. `None` when closed.
    #[must_use]
    pub fn open_ends(&self) -> Option<(EndMarker, EndMarker)> {
        let layout = self.editor().layout();
        if layout.closed {
            return None;
        }
        let (first, last) = (
            layout.samples[0].pose,
            layout.samples[layout.samples.len() - 1].pose,
        );
        let marker = |p: Pose, back| EndMarker {
            at: map_point(p.x, p.y),
            outward: direction(p, back),
        };
        Some((marker(first, true), marker(last, false)))
    }

    /// Map positions of the seams between elements: entry `k` is where element `k + 1` begins.
    #[must_use]
    pub fn seams(&self) -> Vec<[f32; 2]> {
        let layout = self.editor().layout();
        layout
            .element_starts
            .iter()
            .skip(1)
            .map(|&s| {
                // Samples are evenly spaced, so the seam's sample is found by search on distance.
                let at = layout
                    .samples
                    .partition_point(|p| p.s < s)
                    .min(layout.samples.len() - 1);
                let pose = layout.samples[at].pose;
                map_point(pose.x, pose.y)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
