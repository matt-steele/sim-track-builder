//! Terrain curves: a line drawn along the ground whose points each carry a height. The
//! land rises (or sinks) along the line by the height there, holds it across a flat
//! top, and falls back to the rest of the land over the curve's own falloff width, so
//! a ridge, an embankment or a valley is one element instead of many terrain points.
//!
//! Like terrain points, curves are world positions (`x`, `z`) and their shape adds to
//! the natural ground ([`super::Landform`]); the road and the areas still win where
//! they meet it. The shape itself is worked out by [`super::CurveShape`].

use std::fmt;

use serde::{Deserialize, Serialize};

use super::landform::{MAX_COORDINATE_M, MAX_RADIUS_M, MAX_TERRAIN_HEIGHT_M, MIN_RADIUS_M};
use crate::layout::PlanPoint;

/// Most terrain curves one track may have, which bounds memory and export time.
pub const MAX_TERRAIN_CURVES: usize = 64;
/// Most points one terrain curve may have.
pub const MAX_CURVE_POINTS: usize = 128;
/// Closest two neighbouring points of a curve may be, metres, so the line has a
/// direction between them and its heights a distance to change over.
pub const MIN_CURVE_POINT_GAP_M: f64 = 1.0;
/// Longest a curve may be, metres, measured point to point: with the point and curve
/// counts this bounds the samples a land must hold (one every 2 m) and the time each
/// ground node takes.
pub const MAX_CURVE_LENGTH_M: f64 = 10_000.0;
/// Longest all of a track's curves may be together, metres. A ground node may have to
/// weigh every segment in reach, so this bounds the worst case (curves packed into one
/// spot) to well under a millisecond per node.
pub const MAX_TOTAL_CURVE_LENGTH_M: f64 = 20_000.0;
/// Steepest a curve's heights may change between neighbouring points (rise over run):
/// 45 degrees, so the line itself is never a spike.
pub const MAX_CURVE_GRADE: f64 = 1.0;
/// Widest flat top a curve may have, metres (the full width across the line).
pub const MAX_TOP_WIDTH_M: f64 = 200.0;
/// Flat top a new curve gets, metres: a crest about a lane wide.
pub const DEFAULT_TOP_WIDTH_M: f64 = 4.0;
/// Narrowest falloff a curve may have, metres (as a terrain point's smallest radius).
pub const MIN_CURVE_FALLOFF_M: f64 = MIN_RADIUS_M;
/// Widest falloff a curve may have, metres (as a terrain point's largest radius).
pub const MAX_CURVE_FALLOFF_M: f64 = MAX_RADIUS_M;
/// Falloff a new curve gets, metres (as a new terrain point's radius).
pub const DEFAULT_CURVE_FALLOFF_M: f64 = 40.0;
/// Prefix of generated curve ids (`c1`, `c2`, ...).
pub const CURVE_ID_PREFIX: &str = "c";

/// Why a terrain curve is not usable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerrainCurveError {
    /// The curve has no points, or more than [`MAX_CURVE_POINTS`].
    PointCount,
    /// A point is not finite or lies beyond [`MAX_COORDINATE_M`].
    BadPosition,
    /// A point's height is not finite or beyond [`MAX_TERRAIN_HEIGHT_M`].
    BadHeight,
    /// Two neighbouring points are closer than [`MIN_CURVE_POINT_GAP_M`].
    PointsTooClose,
    /// The curve is longer than [`MAX_CURVE_LENGTH_M`].
    TooLong,
    /// Heights change faster than [`MAX_CURVE_GRADE`] between neighbouring points.
    TooSteep,
    /// The flat top is not finite or outside 0..=[`MAX_TOP_WIDTH_M`].
    BadTopWidth,
    /// The falloff is not finite or outside its range.
    BadFalloff,
}

impl fmt::Display for TerrainCurveError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case, naming the limits.
        match self {
            Self::PointCount => write!(
                f,
                "a terrain curve needs between 1 and {MAX_CURVE_POINTS} points"
            ),
            Self::BadPosition => write!(
                f,
                "a terrain curve's points must be within {MAX_COORDINATE_M} m of the origin"
            ),
            Self::BadHeight => write!(
                f,
                "a terrain curve's heights must be between -{MAX_TERRAIN_HEIGHT_M} m and {MAX_TERRAIN_HEIGHT_M} m"
            ),
            Self::PointsTooClose => write!(
                f,
                "a terrain curve's neighbouring points must be at least {MIN_CURVE_POINT_GAP_M} m apart"
            ),
            Self::TooLong => write!(
                f,
                "a terrain curve can be at most {MAX_CURVE_LENGTH_M} m long"
            ),
            Self::TooSteep => write!(
                f,
                "a terrain curve's height can change by at most {MAX_CURVE_GRADE} m per metre between points"
            ),
            Self::BadTopWidth => write!(
                f,
                "a terrain curve's flat top must be between 0 m and {MAX_TOP_WIDTH_M} m wide"
            ),
            Self::BadFalloff => write!(
                f,
                "a terrain curve's falloff must be between {MIN_CURVE_FALLOFF_M} m and {MAX_CURVE_FALLOFF_M} m"
            ),
        }
    }
}

impl std::error::Error for TerrainCurveError {}

/// One point of a terrain curve. Field names are camelCase in a save.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurvePoint {
    /// World X (east), metres.
    pub x: f64,
    /// World Z (south; the plan's north is `-z`), metres.
    pub z: f64,
    /// How far the land is raised here, metres; negative sinks it.
    pub height_m: f64,
}

impl CurvePoint {
    /// The point's plan position (east, north).
    #[must_use]
    pub fn plan(&self) -> PlanPoint {
        (self.x, -self.z)
    }
}

/// A terrain curve, saved in `terrainCurves` of a `.stbtrack`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerrainCurve {
    /// Unique id within the document (`c1`, `c2`, ...).
    pub id: String,
    /// The points the line runs through, in drawing order.
    pub points: Vec<CurvePoint>,
    /// Width of the flat top across the line, metres, at full height.
    pub top_width_m: f64,
    /// Distance past the flat top over which the land returns to its own height, metres.
    pub falloff_m: f64,
}

impl TerrainCurve {
    /// The curve's length point to point, metres.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        path_length(&self.points)
    }

    /// Checks the point count, each point's numbers and gaps, and the shape's widths.
    ///
    /// # Errors
    /// The [`TerrainCurveError`] for the first problem found.
    pub fn check(&self) -> Result<(), TerrainCurveError> {
        // Count, then each point, then neighbouring gaps, then the widths. Range tests
        // fail for NaN too.
        if self.points.is_empty() || self.points.len() > MAX_CURVE_POINTS {
            return Err(TerrainCurveError::PointCount);
        }
        let inside = |v: f64| (-MAX_COORDINATE_M..=MAX_COORDINATE_M).contains(&v);
        for p in &self.points {
            if !(inside(p.x) && inside(p.z)) {
                return Err(TerrainCurveError::BadPosition);
            }
            if !(-MAX_TERRAIN_HEIGHT_M..=MAX_TERRAIN_HEIGHT_M).contains(&p.height_m) {
                return Err(TerrainCurveError::BadHeight);
            }
        }
        check_steps(&self.points)?;
        if !(0.0..=MAX_TOP_WIDTH_M).contains(&self.top_width_m) {
            return Err(TerrainCurveError::BadTopWidth);
        }
        if !(MIN_CURVE_FALLOFF_M..=MAX_CURVE_FALLOFF_M).contains(&self.falloff_m) {
            return Err(TerrainCurveError::BadFalloff);
        }
        Ok(())
    }
}

/// The length of the straight steps through `points`, metres.
fn path_length(points: &[CurvePoint]) -> f64 {
    let gap = |w: &[CurvePoint]| (w[0].x - w[1].x).hypot(w[0].z - w[1].z);
    points.windows(2).map(gap).sum()
}

/// Checks the gaps between neighbouring points: none closer than
/// [`MIN_CURVE_POINT_GAP_M`], none steeper than [`MAX_CURVE_GRADE`], and all together no
/// longer than [`MAX_CURVE_LENGTH_M`].
fn check_steps(points: &[CurvePoint]) -> Result<(), TerrainCurveError> {
    // Each neighbouring pair, then the length.
    for pair in points.windows(2) {
        let gap = (pair[0].x - pair[1].x).hypot(pair[0].z - pair[1].z);
        if gap < MIN_CURVE_POINT_GAP_M {
            return Err(TerrainCurveError::PointsTooClose);
        }
        if (pair[0].height_m - pair[1].height_m).abs() > gap * MAX_CURVE_GRADE {
            return Err(TerrainCurveError::TooSteep);
        }
    }
    if path_length(points) > MAX_CURVE_LENGTH_M {
        return Err(TerrainCurveError::TooLong);
    }
    Ok(())
}

/// Checks a list of curves: at most [`MAX_TERRAIN_CURVES`], unique non-empty ids, and
/// every curve usable.
///
/// # Errors
/// A message saying what is wrong, for the editor to show.
pub fn check_curves(curves: &[TerrainCurve]) -> Result<(), String> {
    // Count, then ids, then each curve.
    if curves.len() > MAX_TERRAIN_CURVES {
        return Err(format!(
            "a track can have at most {MAX_TERRAIN_CURVES} terrain curves"
        ));
    }
    let mut ids: Vec<&str> = curves.iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() != curves.len() || ids.contains(&"") {
        return Err("terrain curves need unique, non-empty ids".to_owned());
    }
    curves
        .iter()
        .try_for_each(TerrainCurve::check)
        .map_err(|e| e.to_string())?;
    // Then their length together.
    if curves.iter().map(TerrainCurve::length_m).sum::<f64>() > MAX_TOTAL_CURVE_LENGTH_M {
        return Err(format!(
            "a track's terrain curves can be at most {MAX_TOTAL_CURVE_LENGTH_M} m long together"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
