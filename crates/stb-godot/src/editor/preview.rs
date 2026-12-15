//! What the top-down view draws, and what a click on it picks (VIZ-12).
//! Points are ground-plane `[x, z]` in metres: x east and z south, so north is up on screen.

use stb_core::layout::{LOOP_DISTANCE_M, LOOP_HEADING_DEG, Layout, LayoutSample};

/// Extra distance beyond the road's edge that still counts as a click on it, metres.
pub const PICK_MARGIN_M: f64 = 2.0;

/// The road's outline and the element each point belongs to.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Preview {
    /// Left edge, in driving order.
    pub left: Vec<[f32; 2]>,
    /// Right edge.
    pub right: Vec<[f32; 2]>,
    /// Centre line.
    pub centre: Vec<[f32; 2]>,
    /// Index of the element at each point.
    pub elements: Vec<i32>,
}

/// Whether the ends meet, for the Close loop control (TRK-12).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoopState {
    /// The layout is a closed circuit.
    pub closed: bool,
    /// An open layout's ends are close enough, and lined up, to close it.
    pub can_close: bool,
    /// Distance between the ends, metres (0 when closed).
    pub gap_m: f64,
}

/// A plan point as a ground-plane `[x, z]`.
fn ground(x: f64, y: f64) -> [f32; 2] {
    [x as f32, (-y) as f32]
}

/// The point `offset` metres to the left of a sample (negative is right).
fn beside(s: &LayoutSample, offset: f64) -> [f32; 2] {
    let (sin, cos) = s.pose.heading.sin_cos();
    ground(s.pose.x - sin * offset, s.pose.y + cos * offset)
}

/// The outline of a built layout.
#[must_use]
pub fn preview(layout: &Layout) -> Preview {
    let samples = &layout.samples;
    Preview {
        left: samples.iter().map(|s| beside(s, s.half_width)).collect(),
        right: samples.iter().map(|s| beside(s, -s.half_width)).collect(),
        centre: samples.iter().map(|s| beside(s, 0.0)).collect(),
        elements: samples
            .iter()
            .map(|s| i32::try_from(s.element).unwrap_or(i32::MAX))
            .collect(),
    }
}

/// The element under a ground point `(x, z)`, if the point is on or near the road.
#[must_use]
pub fn pick(layout: &Layout, x: f64, z: f64) -> Option<usize> {
    let (px, py) = (x, -z);
    layout
        .samples
        .iter()
        .map(|s| {
            (
                (s.pose.x - px).hypot(s.pose.y - py) - s.half_width,
                s.element,
            )
        })
        .filter(|(edge_gap, _)| *edge_gap <= PICK_MARGIN_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, element)| element)
}

/// Whether the layout is closed, or could be.
#[must_use]
pub fn loop_state(layout: &Layout) -> LoopState {
    let (first, last) = (
        layout.samples[0].pose,
        layout.samples[layout.samples.len() - 1].pose,
    );
    let gap_m = layout.end_gap_m();
    let turn = (first.heading - last.heading)
        .sin()
        .atan2((first.heading - last.heading).cos());
    LoopState {
        closed: layout.closed,
        can_close: !layout.closed
            && gap_m <= LOOP_DISTANCE_M
            && turn.abs() <= LOOP_HEADING_DEG.to_radians(),
        gap_m,
    }
}

#[cfg(test)]
mod tests;
