//! The ground a pit lane is laid on at export (T-039, T-144): the main road's surface,
//! held level with its edge beyond it, and where the road itself lies.

use crate::layout::Layout;
use crate::pit::PitGround;
use crate::surface::RoadSurface;

/// The main road of `layout` with heights from `surface`.
pub(super) struct MainRoad<'a> {
    /// The track's plan layout, for finding a point's station and offset.
    pub layout: &'a Layout,
    /// The road's heights along and across it.
    pub surface: &'a dyn RoadSurface,
}

impl MainRoad<'_> {
    /// The station nearest plan point `(x, y)`, its offset from the centreline, and
    /// the road's half width there, metres.
    fn place(&self, x: f64, y: f64) -> (f64, f64, f64) {
        let (s, offset) = self.layout.position_of(x, y, None);
        (s, offset, self.layout.track_at(s).half_width)
    }
}

impl PitGround for MainRoad<'_> {
    /// The height of the road's cross-section at the nearest station, with the
    /// sideways offset held to the road's edges, so a pit lane beside the track sits
    /// level with the road edge it runs along.
    fn height(&self, x: f64, y: f64) -> f64 {
        let (s, offset, half_width) = self.place(x, y);
        let on_road = offset.clamp(-half_width, half_width);
        self.surface.height(s, on_road, half_width, half_width)
    }

    /// How far the point lies beyond the road's edge at its nearest station.
    fn off_road_m(&self, x: f64, y: f64) -> f64 {
        let (_, offset, half_width) = self.place(x, y);
        (offset.abs() - half_width).max(0.0)
    }
}

#[cfg(test)]
mod tests;
