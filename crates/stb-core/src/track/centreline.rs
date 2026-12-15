//! The sampled centreline of a closed track and the trait that produces one.

use std::fmt;

use crate::math::{UP, Vec3};

/// One sample along the centreline, with the local frame and track width.
///
/// `side` is `UP × forward`, the "left" side used by AC's `AC_TIME_n_L`
/// dummies (as measured on Mugello). Lateral offsets are positive towards `side`.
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
        }
    }

    /// The point `lateral` metres from the centre, positive towards `side`.
    #[must_use]
    pub fn point_at(&self, lateral: f64) -> Vec3 {
        self.position + self.side * lateral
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
        // The sample after the last one is the first, one lap further on.
        let next_distance = if index + 1 >= self.frames.len() {
            self.length
        } else {
            next.distance
        };
        let span = next_distance - prev.distance;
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
    }

    /// The largest angle, radians, between the heading at `from` and the heading
    /// anywhere up to `to` (both metres along the lap, `from <= to`, wrapping).
    /// Zero means the stretch is perfectly straight.
    #[must_use]
    pub fn max_heading_change(&self, from: f64, to: f64) -> f64 {
        // Compare each sample in the stretch, and its two ends, with the heading at `from`.
        let start = self.sample_at(from).forward;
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
            .map(|f| f.forward);
        inside
            .chain([self.sample_at(to).forward])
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
                let next_distance = if i + 1 >= count {
                    self.length
                } else {
                    next.distance
                };
                let turn = here.forward.dot(next.forward).clamp(-1.0, 1.0).acos();
                if turn < 1e-12 {
                    f64::INFINITY
                } else {
                    (next_distance - here.distance) / turn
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
