//! The sampled centreline of a closed track and the trait that produces one.

use std::fmt;

use crate::math::{UP, Vec3};
use crate::surface::CrossProfile;

mod insert;
mod thin;
pub use thin::{DEFAULT_MAX_STEP_M, DEFAULT_TOLERANCE_M, ThinSpec};

/// One sample along the centreline, with the local frame and track width.
///
/// `side` is `UP × forward`, the "left" side used by AC's `AC_TIME_n_L`
/// dummies (as measured on Mugello). Lateral offsets are positive towards `side`.
/// `side` stays level: a banked road rises along it by `cross_slope` (a shear,
/// so the road's footprint matches the map), and a climb tilts `forward`. On top of
/// the banking the road may have a cross-section `profile` (a crown or camber),
/// measured from the centre, so `position` is always on the road surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Centre of the track at this sample, metres.
    pub position: Vec3,
    /// Unit direction of travel.
    pub forward: Vec3,
    /// Unit vector across the track, `UP × forward`.
    pub side: Vec3,
    /// Distance along the lap from the start line, metres.
    pub distance: f64,
    /// Road half-width towards `side` ("left"), metres.
    pub half_width_left: f64,
    /// Road half-width away from `side` ("right"), metres.
    pub half_width_right: f64,
    /// Rise per metre towards `side` across the road (banking); 0 on a level road.
    pub cross_slope: f64,
    /// Shape across the road on top of the banking, zero at the centre; flat by default.
    pub profile: CrossProfile,
}

impl Frame {
    /// A flat frame at `position` heading along `forward` (which need not be unit).
    ///
    /// Inputs: the centre point and direction in metres, the distance along
    /// the lap, and the half-widths either side. Output: a frame with unit
    /// `forward` and `side` vectors.
    #[must_use]
    pub fn flat(
        position: Vec3,
        forward: Vec3,
        distance: f64,
        half_width_left: f64,
        half_width_right: f64,
    ) -> Self {
        // Normalise the direction, then derive the across-track vector from it.
        let forward = forward.normalized();
        Self {
            position,
            forward,
            side: UP.cross(forward).normalized(),
            distance,
            half_width_left,
            half_width_right,
            cross_slope: 0.0,
            profile: CrossProfile::FLAT,
        }
    }

    /// The same frame banked by `cross_slope` metres of rise per metre towards `side`.
    #[must_use]
    pub fn with_cross_slope(mut self, cross_slope: f64) -> Self {
        self.cross_slope = cross_slope;
        self
    }

    /// The same frame with cross-section `profile`, recentred so the centre stays at `position`.
    #[must_use]
    pub fn with_profile(mut self, profile: CrossProfile) -> Self {
        self.profile = profile.recentred();
        self
    }

    /// The profile's height `lateral` metres from the centre, relative to the centre.
    fn profile_rise(&self, lateral: f64) -> f64 {
        self.profile
            .height_at(lateral, self.half_width_left, self.half_width_right)
    }

    /// The point `lateral` metres from the centre, positive towards `side`,
    /// on the road's surface (raised or lowered by the banking and the profile).
    #[must_use]
    pub fn point_at(&self, lateral: f64) -> Vec3 {
        self.position + self.across() * lateral + UP * self.profile_rise(lateral)
    }

    /// The point `lateral` metres from the centre on the ground: on the road's
    /// surface between its edges, and level with the nearer edge beyond them,
    /// so grass beside a banked or cambered road does not keep climbing.
    #[must_use]
    pub fn ground_point(&self, lateral: f64) -> Vec3 {
        // The banking and the profile stop at the road's edges.
        let on_road = lateral.clamp(-self.half_width_right, self.half_width_left);
        let rise = self.cross_slope * on_road + self.profile_rise(on_road);
        self.position + self.side * lateral + UP * rise
    }

    /// The road's slope across: `side` plus the banking's rise per metre (not unit length,
    /// so `across() * lateral` keeps the plan offset `lateral`).
    #[must_use]
    pub fn across(&self) -> Vec3 {
        self.side + UP * self.cross_slope
    }

    /// Unit direction of travel on the map (the heading without its climb). Turns are
    /// measured with this, so a crest on a straight is not a bend.
    #[must_use]
    pub fn heading(&self) -> Vec3 {
        // The side is level and square to the heading, so this is level and unit length.
        self.side.cross(UP)
    }

    /// Unit normal of the banked plane through the centre, facing up (the profile
    /// left out, so markers across the road share one up direction).
    #[must_use]
    pub fn normal(&self) -> Vec3 {
        // forward × across faces up for a level road (forward × side = UP).
        self.forward.cross(self.across()).normalized()
    }

    /// Unit normal of the road surface `lateral` metres from the centre, facing up:
    /// the banking plus the profile's slope there. Level with the nearer edge's
    /// banking beyond the road, as [`ground_point`](Self::ground_point) is.
    #[must_use]
    pub fn normal_at(&self, lateral: f64) -> Vec3 {
        // The surface's slope across at this point, then the same cross product as `normal`.
        let on_road = (-self.half_width_right..=self.half_width_left).contains(&lateral);
        let slope = if on_road {
            self.cross_slope
                + self
                    .profile
                    .slope_at(lateral, self.half_width_left, self.half_width_right)
        } else {
            0.0
        };
        self.forward.cross(self.side + UP * slope).normalized()
    }

    /// Full road width at this sample, metres.
    #[must_use]
    pub fn width(&self) -> f64 {
        self.half_width_left + self.half_width_right
    }
}

/// A closed loop of frames, evenly spaced along one lap.
#[derive(Debug, Clone, PartialEq)]
pub struct Centreline {
    /// The samples in driving order. The loop closes from the last back to the first.
    frames: Vec<Frame>,
    /// Lap length in metres.
    length: f64,
}

impl Centreline {
    /// A centreline from its frames and lap length (metres).
    ///
    /// # Errors
    /// [`CentrelineError::Empty`] with no frames, or
    /// [`CentrelineError::BadLength`] if the length is not a positive finite number, or
    /// [`CentrelineError::BadDistances`] unless the frames' distances start at 0, never
    /// decrease, and stay below the length.
    pub fn new(frames: Vec<Frame>, length: f64) -> Result<Self, CentrelineError> {
        // Reject inputs that would make later indexing or UV maths fail.
        if frames.is_empty() {
            return Err(CentrelineError::Empty);
        }
        if !(length.is_finite() && length > 0.0) {
            return Err(CentrelineError::BadLength);
        }
        let sorted = frames
            .windows(2)
            .all(|pair| pair[0].distance <= pair[1].distance);
        let in_lap = frames[0].distance == 0.0 && frames.iter().all(|f| f.distance < length);
        if !(sorted && in_lap) {
            return Err(CentrelineError::BadDistances);
        }
        Ok(Self { frames, length })
    }

    /// The frames in driving order.
    #[must_use]
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// Number of samples in the loop.
    #[must_use]
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Whether there are no samples. Always false, as construction refuses empty loops.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Lap length in metres.
    #[must_use]
    pub fn length(&self) -> f64 {
        self.length
    }

    /// The frame at `index`, wrapping round the loop so the last is followed by
    /// the first. Never panics, because a centreline always has frames.
    #[must_use]
    pub fn wrapped(&self, index: usize) -> &Frame {
        &self.frames[index % self.frames.len()]
    }

    /// Lap distance of the frame after `index`. The one after the last frame is
    /// the first, one lap further on, so this is the lap length there.
    fn next_distance(&self, index: usize) -> f64 {
        // Past the end of the list, the loop closes at the lap length.
        if index + 1 >= self.frames.len() {
            self.length
        } else {
            self.frames[index + 1].distance
        }
    }

    /// A frame interpolated at `distance` metres along the lap. Distances
    /// outside `0..length` wrap round the loop, so -10 is ten metres before the start line.
    #[must_use]
    pub fn sample_at(&self, distance: f64) -> Frame {
        // Wrap into one lap and find the sample at or before it.
        let lap_pos = distance.rem_euclid(self.length);
        let index = self
            .frames
            .partition_point(|f| f.distance <= lap_pos)
            .saturating_sub(1);
        let (prev, next) = (&self.frames[index], self.wrapped(index + 1));
        let span = self.next_distance(index) - prev.distance;
        let blend = if span > 0.0 {
            (lap_pos - prev.distance) / span
        } else {
            0.0
        };
        // Blend position, heading and widths, then rebuild a clean frame.
        Frame::flat(
            prev.position.lerp(next.position, blend),
            prev.forward.lerp(next.forward, blend),
            lap_pos,
            prev.half_width_left + (next.half_width_left - prev.half_width_left) * blend,
            prev.half_width_right + (next.half_width_right - prev.half_width_right) * blend,
        )
        .with_cross_slope(prev.cross_slope + (next.cross_slope - prev.cross_slope) * blend)
        .with_profile(prev.profile.lerp(&next.profile, blend))
    }

    /// Lap length measured in 3D, metres: each step's plan distance combined with
    /// its change in height. Equals [`length`](Self::length) on a level track and
    /// grows with climbs and drops.
    #[must_use]
    pub fn length_3d(&self) -> f64 {
        // Each step runs to the next frame, the last one closing the loop at the lap length.
        let count = self.frames.len();
        (0..count)
            .map(|i| {
                let (here, next) = (self.wrapped(i), self.wrapped(i + 1));
                let rise = next.position.y - here.position.y;
                (self.next_distance(i) - here.distance).hypot(rise)
            })
            .sum()
    }

    /// The largest angle, radians, between the heading at `from` and the heading
    /// anywhere up to `to` (both metres along the lap, `from <= to`, wrapping).
    /// Zero means the stretch is perfectly straight.
    #[must_use]
    pub fn max_heading_change(&self, from: f64, to: f64) -> f64 {
        // Compare each sample in the stretch, and its two ends, with the heading at `from`.
        let start = self.sample_at(from).heading();
        let span = to - from;
        // Frames are in distance order, so the stretch is one run starting at the
        // first frame at or past `from`: walk it instead of scanning the whole lap.
        let count = self.frames.len();
        let first = self
            .frames
            .partition_point(|f| f.distance < from.rem_euclid(self.length));
        let inside = (0..count)
            .map(|k| &self.frames[(first + k) % count])
            .take_while(|f| (f.distance - from).rem_euclid(self.length) <= span)
            .map(Frame::heading);
        inside
            .chain([self.sample_at(to).heading()])
            .map(|dir| start.dot(dir).clamp(-1.0, 1.0).acos())
            .fold(0.0, f64::max)
    }

    /// The tightest turn radius along the lap, metres: sample spacing divided by
    /// the heading change to the next sample. [`f64::INFINITY`] if perfectly straight.
    #[must_use]
    pub fn min_turn_radius(&self) -> f64 {
        // For each sample, compare its heading with the next one's.
        let count = self.frames.len();
        (0..count)
            .map(|i| {
                let (here, next) = (self.wrapped(i), self.wrapped(i + 1));
                let turn = here.heading().dot(next.heading()).clamp(-1.0, 1.0).acos();
                if turn < 1e-12 {
                    f64::INFINITY
                } else {
                    (self.next_distance(i) - here.distance) / turn
                }
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// Twice the signed area of the loop's outline in the ground (x, z) plane, metres squared.
    ///
    /// Positive when the lap runs clockwise on a map whose Z axis points down the page
    /// (calibrated on Mugello); negative when it runs anticlockwise.
    #[must_use]
    pub fn signed_area_xz(&self) -> f64 {
        // Shoelace sum over each edge, the last wrapping back to the first.
        (0..self.frames.len())
            .map(|i| {
                let (a, b) = (self.wrapped(i).position, self.wrapped(i + 1).position);
                a.x * b.z - b.x * a.z
            })
            .sum()
    }

    /// Mean road width over all samples, metres.
    #[must_use]
    pub fn mean_width(&self) -> f64 {
        // Average the per-sample widths.
        self.frames.iter().map(Frame::width).sum::<f64>() / self.frames.len() as f64
    }
}

/// Why a [`Centreline`] could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CentrelineError {
    /// No frames were given.
    Empty,
    /// The lap length is zero, negative, NaN or infinite.
    BadLength,
    /// Frame distances do not start at 0, go backwards, or reach the lap length.
    BadDistances,
}

impl fmt::Display for CentrelineError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::Empty => write!(f, "centreline has no samples"),
            Self::BadLength => write!(f, "centreline lap length must be a positive number"),
            Self::BadDistances => write!(
                f,
                "centreline distances must rise from 0 to under the lap length"
            ),
        }
    }
}

impl std::error::Error for CentrelineError {}

/// Anything that can describe a track as a [`Centreline`]: the flat oval today,
/// the element-based layout editor in milestone M3.
pub trait CentrelineSource {
    /// Why the description could not be turned into a centreline.
    type Error: std::error::Error;

    /// Samples the track into a closed centreline.
    ///
    /// # Errors
    /// Implementation-defined: an invalid description.
    fn centreline(&self) -> Result<Centreline, Self::Error>;
}

#[cfg(test)]
mod tests;
