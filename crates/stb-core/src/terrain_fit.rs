//! Fitting the road's height to the ground under it (T-227, under T-226).
//!
//! Given the natural ground's height along the centreline, [`fit_profile`] picks the
//! few places where an elevation marker is needed so that the road's centre follows the
//! ground within a tolerance band, never climbing faster than a maximum grade. Nothing
//! here knows about the editor or the layout: it works on evenly spaced height samples,
//! so it is plain numbers in and numbers out.
//!
//! The steps, in order:
//! 1. [`limit::limit_grade`] makes the sampled ground into a profile no steeper than the
//!    maximum grade (a rough heightmap would otherwise give a bumpy road);
//! 2. [`select::select_markers`] adds markers where the curve through the markers so far
//!    strays from that profile by more than the band, and wherever two markers are too
//!    far apart.

mod limit;
mod report;
#[cfg(test)]
mod report_tests;
mod select;
#[cfg(test)]
mod tests;

use std::fmt;

pub use limit::limit_grade;
pub use report::{REPORT_GRADE, SteepStretch, steep_stretches};
pub use select::select_markers;

/// Distance between ground samples along the centreline, metres.
pub const DEFAULT_SAMPLE_STEP_M: f64 = 2.0;
/// How far the road's centre may sit from the ground, metres (about 1.5 ft).
pub const DEFAULT_BAND_M: f64 = 0.5;
/// Widest band the fit accepts, metres.
pub const MAX_BAND_M: f64 = 20.0;
/// Steepest the fitted road may climb, as rise over run (12 %).
pub const DEFAULT_MAX_GRADE: f64 = 0.12;
/// Steepest grade the fit accepts (the validator warns above 20 %).
pub const MAX_GRADE_LIMIT: f64 = 0.5;
/// Widest gap between two markers, metres.
pub const DEFAULT_MAX_GAP_M: f64 = 100.0;
/// Closest two markers may be, metres: the editor's own minimum gap between elevation points.
pub const MIN_MARKER_GAP_M: f64 = 1.0;
/// Fewest ground samples the fit works on.
pub const MIN_SAMPLES: usize = 4;

/// What the fit may do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FitSpec {
    /// How far the road's centre may stray from the ground, metres.
    pub band_m: f64,
    /// Steepest grade the fitted road may have (rise over run).
    pub max_grade: f64,
    /// Widest gap between two markers, metres.
    pub max_gap_m: f64,
    /// Distance between ground samples, metres.
    pub step_m: f64,
}

impl Default for FitSpec {
    /// The approved defaults: a half-metre band, 12 % grade, markers at most 100 m apart.
    fn default() -> Self {
        Self {
            band_m: DEFAULT_BAND_M,
            max_grade: DEFAULT_MAX_GRADE,
            max_gap_m: DEFAULT_MAX_GAP_M,
            step_m: DEFAULT_SAMPLE_STEP_M,
        }
    }
}

/// Why a fit was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum FitError {
    /// A setting is outside its range; the text says which.
    BadSpec(String),
    /// Fewer than [`MIN_SAMPLES`] ground samples, or one is not a finite number.
    BadSamples,
}

impl fmt::Display for FitError {
    /// A one-line description for the editor's message.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadSpec(why) => write!(f, "{why}"),
            Self::BadSamples => write!(f, "the ground under the track could not be read"),
        }
    }
}

impl std::error::Error for FitError {}

impl FitSpec {
    /// Checks every number is finite and within its range.
    ///
    /// # Errors
    /// [`FitError::BadSpec`] naming the first setting out of range.
    pub fn check(&self) -> Result<(), FitError> {
        let bad = |why: &str| Err(FitError::BadSpec(why.to_owned()));
        // NaN fails each range test too.
        if !(0.0..=MAX_BAND_M).contains(&self.band_m) {
            return bad(&format!("the band must be between 0 and {MAX_BAND_M} m"));
        }
        if !(self.max_grade > 0.0 && self.max_grade <= MAX_GRADE_LIMIT) {
            return bad("the maximum grade must be above 0 and at most 50 %");
        }
        if !(self.step_m > 0.0 && self.max_gap_m >= MIN_MARKER_GAP_M.max(self.step_m)) {
            return bad("the marker gap must be at least one sample step");
        }
        Ok(())
    }
}

/// One fitted marker: a place along the lap and the height the road's centre has there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FitMarker {
    /// Plan distance along the lap, metres.
    pub s: f64,
    /// Height of the road's centre, metres.
    pub height_m: f64,
}

/// Evenly spaced ground heights along the centreline.
#[derive(Debug, Clone, Copy)]
pub struct GroundProfile<'a> {
    /// The heights, one per sample; sample `i` is at `i * spacing_m()`.
    pub heights_m: &'a [f64],
    /// Lap (or section) length, metres.
    pub length_m: f64,
    /// Whether the lap is closed, so the last sample is followed by the first.
    pub closed: bool,
}

impl GroundProfile<'_> {
    /// Distance between neighbouring samples, metres: the lap divides evenly on a circuit,
    /// and an open section's first and last samples sit on its two ends.
    #[must_use]
    pub fn spacing_m(&self) -> f64 {
        let gaps = if self.closed {
            self.heights_m.len()
        } else {
            self.heights_m.len() - 1
        };
        self.length_m / gaps as f64
    }

    /// Checks there are enough finite samples.
    ///
    /// # Errors
    /// [`FitError::BadSamples`] for too few or a non-finite height or length.
    pub fn check(&self) -> Result<(), FitError> {
        let usable = self.heights_m.len() >= MIN_SAMPLES
            && self.heights_m.iter().all(|h| h.is_finite())
            && self.length_m.is_finite()
            && self.length_m > 0.0;
        if usable {
            Ok(())
        } else {
            Err(FitError::BadSamples)
        }
    }
}

/// Markers that make the road follow `ground` within the spec's band and grade.
/// `pinned` are markers that must stay as they are (ones the user edited): they are
/// always in the result, and the road is fitted round them.
///
/// # Errors
/// [`FitError`] for a bad spec or bad samples.
pub fn fit_profile(
    ground: &GroundProfile<'_>,
    pinned: &[FitMarker],
    spec: &FitSpec,
) -> Result<Vec<FitMarker>, FitError> {
    spec.check()?;
    ground.check()?;
    // Pin the user's markers into the profile, limit its grade, then keep the pins exact.
    let spacing = ground.spacing_m();
    let mut profile = ground.heights_m.to_vec();
    let pins: Vec<(usize, f64)> = pinned
        .iter()
        .map(|m| {
            (
                select::index_of(m.s, spacing, profile.len(), ground.closed),
                m.height_m,
            )
        })
        .collect();
    for &(i, h) in &pins {
        profile[i] = h;
    }
    limit_grade(&mut profile, spacing, spec.max_grade, ground.closed);
    for &(i, h) in &pins {
        profile[i] = h;
    }
    // Choose the markers, then express them as distances.
    let indices = select_markers(&profile, ground, &pins, spec);
    Ok(indices
        .into_iter()
        .map(|i| FitMarker {
            s: i as f64 * spacing,
            height_m: profile[i],
        })
        .collect())
}
