//! Elevation points in the session (T-018): the 3D road, each point as the 3D
//! preview draws it (a knob on each edge and a slide chevron in the middle),
//! the long-section strip, and the edits the Elevation card and the knobs make.
//! Positions are AC1 world metres (Y up), the preview's coordinates.

use stb_core::editor::Edge;
use stb_core::layout::station_at;
use stb_core::math::Vec3;
use stb_core::terrain::SeamShape;
use stb_core::track::Frame;

use super::{Session, describe_error};

/// How far beyond the road's edge a click still counts as on the road, metres,
/// so a click on the kerb line is not refused.
pub const ROAD_GRACE_M: f64 = 1.0;
/// The message for a track with no elements to anchor a point to. A layout
/// always has elements, so the UI should never see it.
const NO_ELEMENTS: &str = "the track has no elements";
/// Edge names the UI passes for height edits.
pub const EDGE_BOTH: &str = "both";
/// The left edge.
pub const EDGE_LEFT_NAME: &str = "left";
/// The right edge.
pub const EDGE_RIGHT_NAME: &str = "right";

/// One elevation point as the preview and the card show it.
#[derive(Debug, Clone, PartialEq)]
pub struct ElevationView {
    /// Stable id, used for every edit.
    pub id: String,
    /// Plan distance along the layout, metres.
    pub s: f64,
    /// The road's left edge at the point, on the surface.
    pub left: Vec3,
    /// The road's right edge at the point.
    pub right: Vec3,
    /// The road's centre at the point.
    pub centre: Vec3,
    /// The direction of travel on the map, for the slide chevron.
    pub heading: Vec3,
    /// Left and right edge heights, metres.
    pub left_m: f64,
    /// Right edge height, metres.
    pub right_m: f64,
    /// Whether the edges move together.
    pub linked: bool,
    /// Grade from the previous point and to the next (rise over run); 0 at an open end.
    pub grade_in: f64,
    /// Grade to the next point.
    pub grade_out: f64,
    /// This point's own hold of the land at the road edge's height, metres, if it has one (T-228).
    pub hold_m: Option<f64>,
    /// This point's own falloff, metres, if it has one (T-228).
    pub falloff_m: Option<f64>,
}

/// The edge for a UI edge name.
fn edge_of(name: &str) -> Result<Edge, String> {
    match name {
        EDGE_BOTH => Ok(Edge::Both),
        EDGE_LEFT_NAME => Ok(Edge::Left),
        EDGE_RIGHT_NAME => Ok(Edge::Right),
        _ => Err(format!("unknown road edge `{name}`")),
    }
}

/// Mean height over plan run between two views, or 0 for no run.
fn grade(from: &ElevationView, to: &ElevationView, run: f64) -> f64 {
    let rise = f64::midpoint(to.left_m, to.right_m) - f64::midpoint(from.left_m, from.right_m);
    if run > 0.0 { rise / run } else { 0.0 }
}

impl Session {
    /// The hold and falloff of the land beside each of `frames`, or none while the land uses
    /// the plain falloff settings.
    #[must_use]
    pub fn road_shapes(&self, frames: &[Frame]) -> Vec<Option<SeamShape>> {
        // With the road fitted to the terrain, each frame's hold and falloff (T-228); with no
        // default shape the list is empty and the plain falloff settings apply.
        self.editor.land_shapes().map_or_else(Vec::new, |land| {
            frames.iter().map(|f| Some(land.at_s(f.distance))).collect()
        })
    }

    /// The road's 3D frames and whether it closes into a circuit.
    ///
    /// # Errors
    /// The surface error as text, for a degenerate layout.
    pub fn road_3d(&self) -> Result<(Vec<Frame>, bool), String> {
        let frames = self.editor.road_frames().map_err(describe_error)?;
        Ok((frames, self.editor.layout().closed))
    }

    /// The elevation points in lap order, as the preview draws them.
    #[must_use]
    pub fn elevation_points(&self) -> Vec<ElevationView> {
        // Resolve each point, then work out the grades between neighbours.
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let mut views: Vec<ElevationView> = doc
            .elevation_points()
            .iter()
            .filter_map(|p| {
                let s = stb_core::editor::lap_s(&p.at, doc.ids(), layout)?;
                let f = self.editor.road_frame_at(s).ok()?;
                Some(ElevationView {
                    id: p.id.clone(),
                    s,
                    left: f.ground_point(f.half_width_left),
                    right: f.ground_point(-f.half_width_right),
                    centre: f.position,
                    heading: f.heading(),
                    left_m: p.left_m,
                    right_m: p.right_m,
                    linked: p.linked,
                    grade_in: 0.0,
                    grade_out: 0.0,
                    hold_m: p.hold_m,
                    falloff_m: p.falloff_m,
                })
            })
            .collect();
        views.sort_by(|a, b| a.s.total_cmp(&b.s));
        self.fill_grades(&mut views);
        views
    }

    /// Sets each view's grades from its neighbours, wrapping round a circuit.
    fn fill_grades(&self, views: &mut [ElevationView]) {
        // On a circuit the run past the last point wraps to the first.
        let layout = self.editor.layout();
        let n = views.len();
        for k in 0..n {
            let next = (k + 1) % n;
            if next == 0 && !layout.closed {
                continue;
            }
            let run = (views[next].s - views[k].s).rem_euclid(layout.length_m);
            let g = grade(&views[k], &views[next], run);
            views[k].grade_out = g;
            views[next].grade_in = g;
        }
    }

    /// The road spot under world point `at`, as a plan distance, or `None` off the road.
    #[must_use]
    pub fn road_spot(&self, at: Vec3) -> Option<f64> {
        // World (x, z) is plan (x, -y); the layout finds the nearest centreline place.
        let layout = self.editor.layout();
        let (s, offset) = layout.position_of(at.x, -at.z, None);
        (offset.abs() <= layout.track_at(s).half_width + ROAD_GRACE_M).then_some(s)
    }

    /// Adds an elevation point on the road under world point `at`, at the road's
    /// current height there, so adding one changes nothing until it is moved.
    /// Returns its id.
    ///
    /// # Errors
    /// A click off the road, or a refused edit, as text.
    pub fn add_elevation_at(&mut self, at: Vec3) -> Result<String, String> {
        let s = self
            .road_spot(at)
            .ok_or("click on the road to add a point")?;
        let station = self.station_at(s)?;
        let height = self
            .editor
            .road_frame_at(s)
            .map_err(describe_error)?
            .position
            .y;
        let now = self.now();
        self.editor
            .add_elevation_point(station, height, now)
            .map_err(describe_error)
    }

    /// Slides elevation point `id` to the road under world point `at`.
    ///
    /// # Errors
    /// A spot off the road, or a refused edit, as text.
    pub fn slide_elevation(&mut self, id: &str, at: Vec3) -> Result<(), String> {
        let s = self.road_spot(at).ok_or("keep the point on the road")?;
        let station = self.station_at(s)?;
        let now = self.now();
        self.editor
            .move_elevation_point(id, station, now)
            .map_err(describe_error)
    }

    /// Sets a height of point `id`; `edge` is `both`, `left` or `right`.
    ///
    /// # Errors
    /// An unknown edge or a refused edit, as text.
    pub fn set_elevation_height(
        &mut self,
        id: &str,
        edge: &str,
        height_m: f64,
    ) -> Result<(), String> {
        let edge = edge_of(edge)?;
        let now = self.now();
        self.editor
            .set_elevation_height(id, edge, height_m, now)
            .map_err(describe_error)
    }

    /// Links or splits point `id`'s edges.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn set_elevation_linked(&mut self, id: &str, linked: bool) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_elevation_linked(id, linked, now)
            .map_err(describe_error)
    }

    /// Removes point `id`.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn remove_elevation(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_elevation_point(id, now)
            .map_err(describe_error)
    }

    /// The road's centre height at `count` (at least 2) even steps along the layout, as
    /// `[distance, height]` pairs in metres, for the long-section strip.
    #[must_use]
    pub fn long_section(&self, count: usize) -> Vec<[f64; 2]> {
        // Sample the surface directly: cheap, and the same heights the road uses.
        let length = self.editor.layout().length_m;
        let steps = count.max(2) - 1;
        (0..=steps)
            .filter_map(|k| {
                let s = length * k as f64 / steps as f64;
                let f = self.editor.road_frame_at(s).ok()?;
                Some([s, f.position.y])
            })
            .collect()
    }

    /// The station at plan distance `s`.
    pub(super) fn station_at(&self, s: f64) -> Result<stb_core::layout::Station, String> {
        let doc = self.editor.document();
        station_at(s, doc.ids(), self.editor.layout())
            .ok_or(NO_ELEMENTS)
            .map_err(str::to_owned)
    }
}

#[cfg(test)]
mod tests;
