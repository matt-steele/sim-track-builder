//! The road surface: how high the road is at every point along and across the lap.
//!
//! Every height in the export (road and collision meshes, the AI line, the grid
//! and pit markers, the terrain that meets the road) comes from one
//! [`RoadSurface`], so nothing else computes heights itself. Today's level road
//! is [`FlatSurface`]; elevation points give an [`ElevationBaseline`], and
//! profile slices add a cross-section on top of it ([`ProfiledSurface`]).
//!
//! Positions along the lap are plan distances `s` in metres (the 2D map's
//! distance, as in [`Frame::distance`](crate::track::Frame)), so anchors stay put
//! when heights change. Across the road, heights are given at the two edges and
//! the baseline is a straight line between them: banking shears the road rather
//! than rotating it, so its footprint matches the map (design choice 3). The
//! profile ([`CrossProfile`]) is added to that line:
//! `height(s, u) = baseline(s, u) + profile(s, u) × half-width`.
//!
//! [`lift`] applies a surface to a flat centreline, giving 3D frames.

mod blend;
mod cross;
mod elevation;
mod lift;
mod pchip;
mod profile;
mod reach;

pub use blend::{ProfileAnchor, ProfileBlend, ProfiledSurface};
pub use cross::{CrossProfile, PROFILE_COLUMNS, column_u};
pub use elevation::{ElevationAnchor, ElevationBaseline};
pub use lift::{lift, lift_frames, tilt_to_grade};
pub use pchip::{CurveError, Ends, MonotoneCubic};
pub use profile::{
    MAX_PROFILE_HEIGHT, MIN_POINT_SPACING_U, Pivot, ProfileCurve, ProfileError, ProfilePoint,
    ProfilePreset, check_points,
};
pub use reach::DIRTY_REACH;

/// Heights (metres, Y up) of the road's two edges at one place along the lap,
/// or their rates of change along it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Section {
    /// Left edge (towards the frame's `side`), metres.
    pub left_m: f64,
    /// Right edge, metres.
    pub right_m: f64,
}

impl Section {
    /// A level section: both edges at `height_m`.
    #[must_use]
    pub const fn level(height_m: f64) -> Self {
        Self {
            left_m: height_m,
            right_m: height_m,
        }
    }

    /// Rise per metre towards the left edge, for a road `half_width_left` and
    /// `half_width_right` metres either side of the centreline. Zero for a zero-width road.
    #[must_use]
    pub fn cross_slope(&self, half_width_left: f64, half_width_right: f64) -> f64 {
        // A straight line from the right edge to the left edge.
        let width = half_width_left + half_width_right;
        if width > 0.0 {
            (self.left_m - self.right_m) / width
        } else {
            0.0
        }
    }

    /// Height `lateral` metres from the centreline (positive towards the left edge),
    /// on the straight line between the edges.
    #[must_use]
    pub fn height_at(&self, lateral: f64, half_width_left: f64, half_width_right: f64) -> f64 {
        // Start at the right edge and climb the cross slope.
        let slope = self.cross_slope(half_width_left, half_width_right);
        if half_width_left + half_width_right > 0.0 {
            self.right_m + (lateral + half_width_right) * slope
        } else {
            f64::midpoint(self.left_m, self.right_m)
        }
    }
}

/// What changed in a surface, for working out which stretch must rebuild.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceEdit {
    /// The elevation anchor at this index (in lap order) was moved, raised or added.
    Elevation(usize),
    /// The profile slice at this index (in lap order) was moved, reshaped or added.
    Profile(usize),
}

/// A stretch of the lap, in plan metres, that an edit changed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LapRange {
    /// Nothing changed.
    Empty,
    /// The whole lap changed.
    Whole,
    /// From `from` to `to` metres. On a closed lap `from > to` means the stretch
    /// runs through the start line. Either end may be infinite on an open section.
    Span {
        /// Start of the stretch, metres.
        from: f64,
        /// End of the stretch, metres.
        to: f64,
    },
}

impl LapRange {
    /// Whether the plan distance `s` (in `0..lap` on a closed lap) is in the stretch.
    #[must_use]
    pub fn contains(&self, s: f64) -> bool {
        // A span that wraps covers both ends of the lap.
        match *self {
            Self::Empty => false,
            Self::Whole => true,
            Self::Span { from, to } if from <= to => (from..=to).contains(&s),
            Self::Span { from, to } => s >= from || s <= to,
        }
    }
}

/// Heights of the road surface, queried by plan distance along the lap.
pub trait RoadSurface {
    /// Edge heights at `s` metres along the lap.
    fn section(&self, s: f64) -> Section;

    /// How fast the edge heights change at `s`: metres of rise per metre along the lap.
    fn section_slope(&self, s: f64) -> Section;

    /// The cross-section added on top of the edge line at `s`. Flat unless the
    /// surface has profile slices.
    fn profile(&self, _s: f64) -> CrossProfile {
        CrossProfile::FLAT
    }

    /// Height of the road surface `lateral` metres from the centreline (positive
    /// towards the left edge) at `s`, on a road `left` and `right` metres either side
    /// of the centreline: the edge line plus the profile.
    fn height(&self, s: f64, lateral: f64, left: f64, right: f64) -> f64 {
        // Baseline first, then the profile on top (the approved order).
        self.section(s).height_at(lateral, left, right)
            + self.profile(s).height_at(lateral, left, right)
    }

    /// The stretch of lap whose heights `edit` can have changed, so live edits
    /// rebuild only the road sectors and terrain tiles that touch it.
    fn dirty_range(&self, edit: SurfaceEdit) -> LapRange;
}

/// The level road at height zero, used when a track has no elevation points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FlatSurface;

impl RoadSurface for FlatSurface {
    /// Level at 0 m everywhere.
    fn section(&self, _s: f64) -> Section {
        Section::default()
    }

    /// Never rises.
    fn section_slope(&self, _s: f64) -> Section {
        Section::default()
    }

    /// Nothing to edit, so nothing changes.
    fn dirty_range(&self, _edit: SurfaceEdit) -> LapRange {
        LapRange::Empty
    }
}

#[cfg(test)]
mod tests;
