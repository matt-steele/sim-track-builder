//! Profile slices in the session: each slice as the map draws it (a bar across the
//! road), picking one, the road's fall across for the map's shading, and the map
//! edits (add where the road is clicked, slide along it, remove). Map coordinates
//! are metres with x east and y south, as the rest of the preview.

use stb_core::editor::lap_s;
use stb_core::surface::RoadSurface;

use super::line::{to_map, to_plan};
use super::{Session, describe_error};

/// How far beyond the road's edge a click still counts as on the road, metres.
pub const SLICE_GRACE_M: f64 = 1.0;

/// One profile slice as the map and the inspector show it.
#[derive(Debug, Clone, PartialEq)]
pub struct SliceView {
    /// Stable id, used for every edit.
    pub id: String,
    /// Its number in lap order, from 1, as the map labels it.
    pub number: usize,
    /// Plan distance along the layout, metres.
    pub s: f64,
    /// The road's left edge at the slice, map metres.
    pub left: [f32; 2],
    /// The road's right edge at the slice, map metres.
    pub right: [f32; 2],
    /// The id of the preset its points match, or empty for an edited shape.
    pub preset: &'static str,
    /// Its pivot: `centre`, `leftEdge` or `rightEdge`.
    pub pivot: &'static str,
    /// The element it sits on, as a 0-based index.
    pub element: usize,
}

/// The road's fall across at one place, for the map's shading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FallSample {
    /// Map position on the centreline, metres.
    pub at: [f32; 2],
    /// How far the right edge sits below the left, as a fraction of the half-width
    /// (positive falls right, negative falls left, 0 level).
    pub fall: f64,
}

impl Session {
    /// The profile slices in lap order, as the map draws them.
    #[must_use]
    pub fn profile_slices(&self) -> Vec<SliceView> {
        // Resolve each slice to its spot, then number them in lap order.
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let mut views: Vec<SliceView> = doc
            .profile_slices()
            .iter()
            .filter_map(|v| {
                let s = lap_s(&v.at, doc.ids(), layout)?;
                let sample = layout.track_at(s);
                let (sin, cos) = sample.pose.heading.sin_cos();
                let (x, y, w) = (sample.pose.x, sample.pose.y, sample.half_width);
                Some(SliceView {
                    id: v.id.clone(),
                    number: 0,
                    s,
                    left: to_map(x - w * sin, y + w * cos),
                    right: to_map(x + w * sin, y - w * cos),
                    preset: v.shape.matching_preset().map_or("", |p| p.id()),
                    pivot: pivot_name(v.shape.pivot),
                    element: doc.ids().iter().position(|id| *id == v.at.element)?,
                })
            })
            .collect();
        views.sort_by(|a, b| a.s.total_cmp(&b.s));
        for (k, v) in views.iter_mut().enumerate() {
            v.number = k + 1;
        }
        views
    }

    /// The id of the slice whose bar passes within `radius_m` of map position `at`.
    #[must_use]
    pub fn profile_slice_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        // Distance from the point to each bar's segment.
        self.profile_slices()
            .into_iter()
            .map(|v| (segment_distance(at, v.left, v.right), v.id))
            .filter(|(d, _)| *d <= radius_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    /// The plan distance of the road under map position `at`, or `None` when it is
    /// more than `grace_m` beyond the road's edge.
    fn slice_spot(&self, at: [f64; 2], grace_m: f64) -> Option<f64> {
        let layout = self.editor.layout();
        let (x, y) = to_plan(at);
        let (s, offset) = layout.position_of(x, y, None);
        (offset.abs() <= layout.track_at(s).half_width + grace_m).then_some(s)
    }

    /// Adds a slice where map position `at` is on the road; returns its id.
    ///
    /// # Errors
    /// A click off the road, or a refused edit, as text.
    pub fn add_profile_slice_at(&mut self, at: [f64; 2]) -> Result<String, String> {
        self.add_profile_slice_near(at, SLICE_GRACE_M)
    }

    /// Adds a slice where map position `at` is within `grace_m` of the road (the
    /// map passes about 20 pixels' worth, so a click near the edge still lands).
    ///
    /// # Errors
    /// A click too far from the road, or a refused edit, as text.
    pub fn add_profile_slice_near(&mut self, at: [f64; 2], grace_m: f64) -> Result<String, String> {
        let s = self
            .slice_spot(at, grace_m)
            .ok_or("click on the road to add a slice")?;
        let station = self.station_at(s)?;
        let now = self.now();
        self.editor
            .add_profile_slice(station, now)
            .map_err(describe_error)
    }

    /// Slides slice `id` to the road under map position `at`.
    ///
    /// # Errors
    /// A spot off the road, or a refused edit, as text.
    pub fn move_profile_slice_to(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        let s = self
            .slice_spot(at, SLICE_GRACE_M)
            .ok_or("keep the slice on the road")?;
        self.move_profile_slice_to_s(id, s)
    }

    /// Slides slice `id` to plan distance `s` (wrapped or clamped onto the lap), for
    /// the card's position slider.
    ///
    /// # Errors
    /// A distance that is not a number, or a refused edit, as text.
    pub fn move_profile_slice_to_s(&mut self, id: &str, s: f64) -> Result<(), String> {
        if !s.is_finite() {
            return Err(format!("{s} is not a distance along the track"));
        }
        let station = self.station_at(self.lap_distance(s))?;
        let now = self.now();
        self.editor
            .move_profile_slice(id, station, now)
            .map_err(describe_error)
    }

    /// Adds a slice `ahead_m` metres past slice `id` (wrapping a circuit) with the
    /// same cross-section; returns the new id.
    ///
    /// # Errors
    /// An unknown slice, a distance that is not a number, or a refused edit, as text.
    pub fn duplicate_profile_slice_ahead(
        &mut self,
        id: &str,
        ahead_m: f64,
    ) -> Result<String, String> {
        // Find where the slice is now, then step ahead along the lap.
        let from = self
            .profile_slices()
            .iter()
            .find(|v| v.id == id)
            .map(|v| v.s)
            .ok_or_else(|| format!("there is no profile slice {id}"))?;
        if !ahead_m.is_finite() {
            return Err(format!("{ahead_m} is not a distance along the track"));
        }
        let station = self.station_at(self.lap_distance(from + ahead_m))?;
        let now = self.now();
        self.editor
            .duplicate_profile_slice(id, station, now)
            .map_err(describe_error)
    }

    /// Removes slice `id`.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn remove_profile_slice(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_profile_slice(id, now)
            .map_err(describe_error)
    }

    /// The road's fall across at `count` (at least 2) even steps along the layout.
    #[must_use]
    pub fn profile_fall(&self, count: usize) -> Vec<FallSample> {
        // The blended profile's edges, straight from the surface.
        let Ok(surface) = self.editor.road_surface() else {
            return Vec::new();
        };
        let layout = self.editor.layout();
        let steps = count.max(2) - 1;
        (0..=steps)
            .map(|k| {
                let s = layout.length_m * k as f64 / steps as f64;
                let (pose, profile) = (layout.track_at(s).pose, surface.profile(s));
                FallSample {
                    at: to_map(pose.x, pose.y),
                    fall: (profile.value(-1.0) - profile.value(1.0)) / 2.0,
                }
            })
            .collect()
    }
}

/// The UI name of a pivot.
pub(super) const fn pivot_name(pivot: stb_core::surface::Pivot) -> &'static str {
    use stb_core::surface::Pivot;
    match pivot {
        Pivot::Centre => "centre",
        Pivot::LeftEdge => "leftEdge",
        Pivot::RightEdge => "rightEdge",
    }
}

/// Distance from map point `p` to the segment from `a` to `b`, metres.
fn segment_distance(p: [f64; 2], a: [f32; 2], b: [f32; 2]) -> f64 {
    // Project onto the segment, clamped to its ends.
    let (ax, ay) = (f64::from(a[0]), f64::from(a[1]));
    let (dx, dy) = (f64::from(b[0]) - ax, f64::from(b[1]) - ay);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((p[0] - ax) * dx + (p[1] - ay) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - ax - dx * t).hypot(p[1] - ay - dy * t)
}

#[cfg(test)]
pub(super) mod tests;
