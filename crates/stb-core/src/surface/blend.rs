//! Blending profile slices along the lap, and the road surface that puts the
//! blended profile on top of the elevation baseline.
//!
//! Each column across the road blends along the lap on its own, with a monotone
//! cubic through the slices' heights at that column: no overshoot, so a 4% camber
//! never briefly becomes 5% between slices. Closed laps wrap through the start
//! line; open sections hold the end slices' shapes.

use super::cross::{CrossProfile, PROFILE_COLUMNS};
use super::elevation::ElevationBaseline;
use super::pchip::{CurveError, Ends, MonotoneCubic};
use super::reach::anchor_reach;
use super::{LapRange, RoadSurface, Section, SurfaceEdit};

/// A profile slice resolved to a plan distance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfileAnchor {
    /// Plan distance along the lap, metres.
    pub s: f64,
    /// The slice's cross-section on the shared columns.
    pub profile: CrossProfile,
}

/// The road's cross-section anywhere on the lap, blended between slices.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileBlend {
    /// The slices' plan distances, in lap order.
    positions: Vec<f64>,
    /// One curve per column, or empty with no slices.
    columns: Vec<MonotoneCubic>,
    /// The shape everywhere when there are no slices.
    default: CrossProfile,
    /// Closed lap or open section.
    ends: Ends,
}

impl ProfileBlend {
    /// A blend through `anchors` (any order). With none the whole road takes
    /// `default`. `ends` is [`Ends::Periodic`] with the lap length for a circuit,
    /// or [`Ends::Clamped`] for an open section.
    ///
    /// # Errors
    /// [`CurveError`] for a non-finite position, two slices at one place, or a
    /// slice outside a closed lap.
    pub fn new(
        anchors: &[ProfileAnchor],
        default: CrossProfile,
        ends: Ends,
    ) -> Result<Self, CurveError> {
        // Lap order, then one curve per column through the slices' heights there.
        let mut anchors = anchors.to_vec();
        anchors.sort_by(|a, b| a.s.total_cmp(&b.s));
        let columns = if anchors.is_empty() {
            Vec::new()
        } else {
            (0..PROFILE_COLUMNS)
                .map(|j| {
                    let knots: Vec<_> = anchors
                        .iter()
                        .map(|a| (a.s, a.profile.columns()[j]))
                        .collect();
                    MonotoneCubic::new(&knots, ends)
                })
                .collect::<Result<_, _>>()?
        };
        Ok(Self {
            positions: anchors.iter().map(|a| a.s).collect(),
            columns,
            default,
            ends,
        })
    }

    /// The slices' plan distances, in lap order.
    #[must_use]
    pub fn positions(&self) -> &[f64] {
        &self.positions
    }

    /// The cross-section at plan distance `s`.
    #[must_use]
    pub fn at(&self, s: f64) -> CrossProfile {
        // No slices: the default shape everywhere.
        if self.columns.is_empty() {
            return self.default;
        }
        let mut columns = [0.0; PROFILE_COLUMNS];
        for (h, curve) in columns.iter_mut().zip(&self.columns) {
            *h = curve.value(s);
        }
        CrossProfile::from_columns(columns)
    }

    /// The stretch the slice at `index` (lap order) can change.
    #[must_use]
    pub fn dirty(&self, index: usize) -> LapRange {
        anchor_reach(&self.positions, index, self.ends)
    }
}

/// The full road surface: the elevation baseline with the blended profile on top.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfiledSurface {
    /// Edge heights along the lap.
    baseline: ElevationBaseline,
    /// Cross-section along the lap.
    profile: ProfileBlend,
}

impl ProfiledSurface {
    /// The surface from its two parts.
    #[must_use]
    pub const fn new(baseline: ElevationBaseline, profile: ProfileBlend) -> Self {
        Self { baseline, profile }
    }

    /// The elevation baseline.
    #[must_use]
    pub const fn baseline(&self) -> &ElevationBaseline {
        &self.baseline
    }

    /// The profile blend.
    #[must_use]
    pub const fn profile_blend(&self) -> &ProfileBlend {
        &self.profile
    }
}

impl RoadSurface for ProfiledSurface {
    /// The baseline's edge heights.
    fn section(&self, s: f64) -> Section {
        self.baseline.section(s)
    }

    /// The baseline's edge slopes.
    fn section_slope(&self, s: f64) -> Section {
        self.baseline.section_slope(s)
    }

    /// The blended cross-section.
    fn profile(&self, s: f64) -> CrossProfile {
        self.profile.at(s)
    }

    /// The baseline's reach for an elevation edit, the blend's for a profile edit.
    fn dirty_range(&self, edit: SurfaceEdit) -> LapRange {
        match edit {
            SurfaceEdit::Elevation(_) => self.baseline.dirty_range(edit),
            SurfaceEdit::Profile(index) => self.profile.dirty(index),
        }
    }
}

#[cfg(test)]
mod tests;
