//! Builds a whole layout: places each element where the last one ended, fades
//! width joins, resamples evenly, and closes the loop when the ends line up.

use std::fmt;

use super::blend::{Placed, blend_width_joins};
use super::check::{MAX_LAYOUT_LENGTH_M, fade_seam, validate};
use super::features::{CornerFeature, element_corners};
use super::nearest::NearestCache;
use super::place::rotate_pose;
use super::spec::{Pose, TrackSpec};
use super::table::{Table, build_table};
use crate::math::Vec3;
use crate::track::{Centreline, CentrelineError, CentrelineSource};

/// Spacing of the output samples, metres (as the web app).
pub const SAMPLE_STEP_M: f64 = 0.25;
/// The ends must be this close to close the loop, metres (TRK-12).
pub const LOOP_DISTANCE_M: f64 = 1.0;
/// ... and their headings this close, degrees.
pub const LOOP_HEADING_DEG: f64 = 5.0;
/// Most elements a layout may have, which bounds memory use.
pub const MAX_ELEMENTS: usize = 500;
/// Spacing of the layout's centreline, metres: the bottom of MESH-1's 0.5 to 2 m,
/// and a whole number of plan samples so every frame is an exact sample. Export
/// thins it adaptively (T-025), so plain stretches end up as much as 2 m apart.
pub const EXPORT_STEP_M: f64 = 0.5;

/// One evenly spaced sample of a layout, in the plan view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutSample {
    /// Distance from the start, metres.
    pub s: f64,
    /// Position and heading.
    pub pose: Pose,
    /// Signed curvature, 1/m, positive left.
    pub curvature: f64,
    /// Half track width, metres.
    pub half_width: f64,
    /// Metres the left edge is trimmed in (negative) or out (positive) from the half
    /// width; zero unless the track has edge trims (see `crate::trim`).
    pub trim_left: f64,
    /// The same for the right edge.
    pub trim_right: f64,
    /// Index of the element the sample lies in.
    pub element: usize,
}

/// A built layout.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// Samples from start to end, both included. When closed the last equals the first.
    /// Fixed once built: position lookups keep a grid of them (see `nearest`).
    pub samples: Vec<LayoutSample>,
    /// Distance where each element starts, metres.
    pub element_starts: Vec<f64>,
    /// Total centreline length, metres.
    pub length_m: f64,
    /// True when the layout was closed into a circuit.
    pub closed: bool,
    /// The corners in driving order, for the racing line (LINE-1).
    pub corners: Vec<CornerFeature>,
    /// The samples' grid for [`Layout::position_of`], built on first use (T-029).
    pub(crate) nearest: NearestCache,
}

/// Why a layout could not be built or exported.
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutError {
    /// The layout has no elements, or more than [`MAX_ELEMENTS`].
    BadElementCount(usize),
    /// Element `n` has a width, angle or slider value that is not a usable number.
    BadNumber(usize),
    /// The start position, heading or rotation is not a usable number.
    BadPlacement,
    /// The layout is longer than the limit; holds its length, metres.
    TooLong(f64),
    /// Export needs a closed circuit; holds the gap between the ends, metres.
    NotClosed(f64),
    /// The samples could not form a centreline.
    Centreline(CentrelineError),
}

impl fmt::Display for LayoutError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadElementCount(n) => {
                write!(f, "a track needs 1 to {MAX_ELEMENTS} elements, not {n}")
            }
            Self::BadNumber(i) => write!(
                f,
                "element {} has a value that is not a usable number",
                i + 1
            ),
            Self::BadPlacement => write!(f, "the track's start or rotation is not a usable number"),
            Self::TooLong(m) => write!(
                f,
                "the track is {m:.0} m long; the limit is {MAX_LAYOUT_LENGTH_M:.0} m"
            ),
            Self::NotClosed(gap) => write!(
                f,
                "close the track into a circuit first (ends are {gap:.1} m apart)"
            ),
            Self::Centreline(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for LayoutError {}

/// Plan position `(x east, y north)` in world space: x stays, north is -Z, ground at y = 0.
#[must_use]
pub fn to_world(x: f64, y: f64) -> Vec3 {
    Vec3::new(x, 0.0, -y)
}

/// The sample `s` metres along a placed table (interpolated between fine entries).
fn sample_table(placed: &Placed, s: f64, element: usize) -> LayoutSample {
    let table: &Table = &placed.table;
    let steps = table.steps as f64;
    let position = ((s - placed.start_s) / table.length_m * steps).clamp(0.0, steps);
    let lower = (position.floor() as usize).min(table.steps);
    let upper = (lower + 1).min(table.steps);
    let blend = position - lower as f64;
    let lerp = |v: &[f64]| v[lower] + (v[upper] - v[lower]) * blend;
    LayoutSample {
        s,
        pose: Pose {
            x: lerp(&table.x),
            y: lerp(&table.y),
            heading: lerp(&table.heading),
        },
        curvature: lerp(&table.curvature),
        half_width: lerp(&table.half_width),
        trim_left: 0.0,
        trim_right: 0.0,
        element,
    }
}

/// Evenly spaced samples over all placed tables, both ends included.
fn resample(placed: &[Placed], total: f64) -> Vec<LayoutSample> {
    let count = ((total / SAMPLE_STEP_M).ceil() as usize).max(1);
    let step = total / count as f64;
    let mut element = 0;
    (0..=count)
        .map(|k| {
            let s = if k == count { total } else { k as f64 * step };
            while element + 1 < placed.len() && s >= placed[element + 1].start_s {
                element += 1;
            }
            sample_table(&placed[element], s, element)
        })
        .collect()
}

/// Wraps an angle into -π..π.
fn wrap(a: f64) -> f64 {
    a.sin().atan2(a.cos())
}

/// Spreads the gap between the ends over the lap so the last sample meets the first exactly.
fn close(samples: &mut [LayoutSample], dx: f64, dy: f64, dh: f64, total: f64) {
    let first = samples[0].pose;
    let last = samples.len() - 1;
    for (i, p) in samples.iter_mut().enumerate() {
        let k = p.s / total;
        p.curvature += dh / total;
        p.pose.heading += dh * k;
        if i == last {
            (p.pose.x, p.pose.y) = (first.x, first.y);
        } else {
            p.pose.x += dx * k;
            p.pose.y += dy * k;
        }
    }
}

/// Builds the layout for `spec`.
///
/// # Errors
/// [`LayoutError::BadElementCount`] for an empty or oversized layout.
pub fn build_layout(spec: &TrackSpec) -> Result<Layout, LayoutError> {
    validate(spec)?;
    let n = spec.elements.len();
    // Each element starts where the previous one ended; the rotation turns the start pose.
    let mut start = rotate_pose(
        spec.start.unwrap_or_default(),
        spec.rotation_rad.unwrap_or(0.0),
    );
    let (mut placed, mut start_s, mut corners) = (Vec::with_capacity(n), 0.0, Vec::new());
    for (index, element) in spec.elements.iter().enumerate() {
        let table = build_table(element, start);
        start = table.end();
        let length = table.length_m;
        corners.extend(element_corners(element, index, start_s, length));
        placed.push(Placed { table, start_s });
        start_s += length;
    }
    blend_width_joins(&mut placed);
    let mut samples = resample(&placed, start_s);
    let (first, end) = (placed[0].table.pose(0), start);
    let (dx, dy, dh) = (
        first.x - end.x,
        first.y - end.y,
        wrap(first.heading - end.heading),
    );
    let closed =
        spec.closed && dx.hypot(dy) <= LOOP_DISTANCE_M && dh.abs() <= LOOP_HEADING_DEG.to_radians();
    if closed {
        close(&mut samples, dx, dy, dh, start_s);
        fade_seam(&mut samples);
    }
    Ok(Layout {
        samples,
        element_starts: placed.iter().map(|p| p.start_s).collect(),
        length_m: start_s,
        closed,
        corners,
        nearest: NearestCache::default(),
    })
}

impl Layout {
    /// Gap between the last sample and the first, metres (0 when closed).
    #[must_use]
    pub fn end_gap_m(&self) -> f64 {
        let (a, b) = (
            self.samples[0].pose,
            self.samples[self.samples.len() - 1].pose,
        );
        (a.x - b.x).hypot(a.y - b.y)
    }

    /// The closed circuit as a world-space centreline.
    ///
    /// # Errors
    /// [`LayoutError::NotClosed`] for an open layout.
    pub fn centreline(&self) -> Result<Centreline, LayoutError> {
        if !self.closed {
            return Err(LayoutError::NotClosed(self.end_gap_m()));
        }
        // The last sample repeats the first, so it is left out; the rest are thinned
        // to the export spacing so meshes are not denser than they need to be.
        let stride = (EXPORT_STEP_M / SAMPLE_STEP_M).round().max(1.0) as usize;
        let frames = self.samples[..self.samples.len() - 1]
            .iter()
            .step_by(stride)
            .map(LayoutSample::frame)
            .collect();
        Centreline::new(frames, self.length_m).map_err(LayoutError::Centreline)
    }
}

impl CentrelineSource for TrackSpec {
    type Error = LayoutError;

    /// Builds the layout and returns its closed centreline.
    fn centreline(&self) -> Result<Centreline, LayoutError> {
        build_layout(self)?.centreline()
    }
}

#[cfg(test)]
mod tests;
