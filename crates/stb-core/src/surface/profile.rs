//! One profile slice's cross-section: points across the road, a pivot and the
//! presets (flat, crowned, camber left, camber right).
//!
//! Points sit at `u` from −1 (left edge) to +1 (right edge) with heights `h` as
//! fractions of the half-width, so 0.02 is a 2% fall from the centre to an edge on
//! any width. Between points the curve is a monotone cubic with open ends: smooth,
//! never overshooting a point, and a straight line when there are only two points.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::cross::{CrossProfile, PROFILE_COLUMNS, column_u};
use super::pchip::{Ends, MonotoneCubic};

/// Highest or lowest a profile point may be, as a fraction of the half-width
/// (12%: steeper than any real road's crown or camber).
pub const MAX_PROFILE_HEIGHT: f64 = 0.12;
/// Closest two profile points may sit across the road, in `u` (2.5% of the width).
pub const MIN_POINT_SPACING_U: f64 = 0.05;
/// Fractions to percent, for messages.
const PERCENT: f64 = 100.0;
/// Fall from the centre to each edge of the crowned preset (2%).
const CROWN: f64 = 0.02;
/// Rise from one edge to the other of the camber presets (4% each side of the centre).
const CAMBER: f64 = 0.04;

/// One point of a cross-section.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProfilePoint {
    /// Across the road: −1 left edge, 0 centre, +1 right edge.
    pub u: f64,
    /// Height as a fraction of the half-width.
    pub h: f64,
}

/// Where a slice's cross-section is pinned to the elevation baseline (approved choice 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pivot {
    /// The centreline stays on the baseline; a crown drops the edges below it.
    #[default]
    Centre,
    /// The left edge stays on the baseline.
    LeftEdge,
    /// The right edge stays on the baseline.
    RightEdge,
}

impl Pivot {
    /// The pivot's position across the road, in `u`.
    #[must_use]
    pub const fn u(self) -> f64 {
        match self {
            Self::Centre => 0.0,
            Self::LeftEdge => -1.0,
            Self::RightEdge => 1.0,
        }
    }
}

/// The built-in cross-sections offered for every slice. Saved by [`id`](ProfilePreset::id).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProfilePreset {
    /// Level across.
    #[default]
    Flat,
    /// A 2% fall from the centre to each edge.
    Crowned,
    /// Falls towards the left edge (4% across).
    CamberLeft,
    /// Falls towards the right edge (4% across).
    CamberRight,
}

impl ProfilePreset {
    /// Every preset, in the order the editor lists them.
    pub const ALL: [Self; 4] = [
        Self::Flat,
        Self::Crowned,
        Self::CamberLeft,
        Self::CamberRight,
    ];

    /// Stable id for saves and the UI.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Crowned => "crowned",
            Self::CamberLeft => "camberLeft",
            Self::CamberRight => "camberRight",
        }
    }

    /// The name shown in the editor.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::Crowned => "Crowned",
            Self::CamberLeft => "Camber left",
            Self::CamberRight => "Camber right",
        }
    }

    /// The preset as seen driving the other way: left and right swap.
    #[must_use]
    pub const fn mirrored(self) -> Self {
        match self {
            Self::CamberLeft => Self::CamberRight,
            Self::CamberRight => Self::CamberLeft,
            other => other,
        }
    }

    /// The preset with this id, if any.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.id() == id)
    }

    /// The preset as a cross-section on the shared columns, pinned at the centre,
    /// ready to put on a frame.
    #[must_use]
    pub fn cross_profile(self) -> CrossProfile {
        // The presets are checked by their own tests, so they always build; flat is the safe fallback.
        ProfileCurve::new(&self.points(), Pivot::Centre)
            .map_or(CrossProfile::FLAT, |curve| curve.columns())
    }

    /// The preset's points, left edge first.
    #[must_use]
    pub fn points(self) -> Vec<ProfilePoint> {
        // Each preset as (u, h) pairs.
        let pairs: &[(f64, f64)] = match self {
            Self::Flat => &[(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0)],
            Self::Crowned => &[(-1.0, -CROWN), (0.0, 0.0), (1.0, -CROWN)],
            Self::CamberLeft => &[(-1.0, -CAMBER), (1.0, CAMBER)],
            Self::CamberRight => &[(-1.0, CAMBER), (1.0, -CAMBER)],
        };
        pairs.iter().map(|&(u, h)| ProfilePoint { u, h }).collect()
    }
}

/// Why a cross-section could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileError {
    /// Fewer than two points.
    TooFewPoints,
    /// The first point is not on the left edge or the last not on the right.
    EdgesMissing,
    /// Points are out of order or closer than [`MIN_POINT_SPACING_U`].
    TooClose,
    /// A height is not a number or beyond [`MAX_PROFILE_HEIGHT`].
    BadHeight,
}

impl fmt::Display for ProfileError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::TooFewPoints => write!(f, "a profile needs at least two points"),
            Self::EdgesMissing => write!(f, "a profile must start and end on the road edges"),
            Self::TooClose => write!(f, "profile points must be in order and not too close"),
            Self::BadHeight => write!(
                f,
                "a profile height must be within ±{}% of the half-width",
                MAX_PROFILE_HEIGHT * PERCENT
            ),
        }
    }
}

impl std::error::Error for ProfileError {}

/// Checks `points` make a usable cross-section (see [`ProfileError`]).
///
/// # Errors
/// The first rule the points break.
pub fn check_points(points: &[ProfilePoint]) -> Result<(), ProfileError> {
    // Count, edges, spacing, then heights.
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return Err(ProfileError::TooFewPoints);
    };
    if points.len() < 2 {
        return Err(ProfileError::TooFewPoints);
    }
    // The edges must be exact, so each point's u means the same on every width.
    if first.u.total_cmp(&-1.0).is_ne() || last.u.total_cmp(&1.0).is_ne() {
        return Err(ProfileError::EdgesMissing);
    }
    let crowded = |gap: f64| gap.is_nan() || gap < MIN_POINT_SPACING_U;
    if points.windows(2).any(|p| crowded(p[1].u - p[0].u)) {
        return Err(ProfileError::TooClose);
    }
    if points
        .iter()
        .any(|p| p.h.is_nan() || p.h.abs() > MAX_PROFILE_HEIGHT)
    {
        return Err(ProfileError::BadHeight);
    }
    Ok(())
}

/// A checked cross-section, ready to evaluate.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileCurve {
    /// The curve through the points.
    curve: MonotoneCubic,
    /// The curve's height at the pivot, subtracted so the pivot sits on the baseline.
    offset: f64,
}

impl ProfileCurve {
    /// The cross-section through `points`, pinned at `pivot`.
    ///
    /// # Errors
    /// See [`check_points`].
    pub fn new(points: &[ProfilePoint], pivot: Pivot) -> Result<Self, ProfileError> {
        // Check, fit, then measure the pivot.
        check_points(points)?;
        let knots: Vec<(f64, f64)> = points.iter().map(|p| (p.u, p.h)).collect();
        let curve = MonotoneCubic::new(&knots, Ends::Open).map_err(|_| ProfileError::TooClose)?;
        let offset = curve.value(pivot.u());
        Ok(Self { curve, offset })
    }

    /// Height at `u`, relative to the pivot, as a fraction of the half-width.
    #[must_use]
    pub fn height(&self, u: f64) -> f64 {
        self.curve.value(u) - self.offset
    }

    /// Height at `u` on the points' own scale, before pinning at the pivot.
    #[must_use]
    pub fn unpinned(&self, u: f64) -> f64 {
        self.curve.value(u)
    }

    /// The curve on the shared columns, ready to blend.
    #[must_use]
    pub fn columns(&self) -> CrossProfile {
        // Evaluate once per column.
        let mut columns = [0.0; PROFILE_COLUMNS];
        for (j, h) in columns.iter_mut().enumerate() {
            *h = self.height(column_u(j));
        }
        CrossProfile::from_columns(columns)
    }
}

#[cfg(test)]
mod tests;
