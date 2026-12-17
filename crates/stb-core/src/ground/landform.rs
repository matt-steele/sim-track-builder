//! Land terrain (ground model, L 1/4): the natural ground away from the road and the
//! drivable areas. It is a flat plane at a base height plus the sum of every terrain
//! point's bump, as Matt's concept describes ("the ground is the flat plane plus the
//! sum of every point's deformation").
//!
//! Each [`TerrainPoint`] has a plan position, a height and a radius. Its bump is the
//! height times a smooth falloff that is 1 at the point, eases out with zero slope,
//! and reaches zero at the radius, so a single point makes a round hill (or hollow,
//! for a negative height) with no rim. Points are world positions (`x`, `z`), not
//! track-relative, so the land stays put when the layout changes.
//!
//! The road and the areas are worked out first; the land meets them afterwards (see
//! the land export), so a terrain point never moves the road.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::curve_shape::CurveShape;
use super::imported::ImportedGround;
use super::relief::Relief;
use super::terrain_curve::TerrainCurve;
use crate::layout::PlanPoint;
use crate::terrain::smoothstep;

/// Most terrain points one track may have, which bounds memory and export time.
pub const MAX_TERRAIN_POINTS: usize = 256;
/// Smallest radius a terrain point may have, metres: a few land grid cells, so its
/// bump is still drawn as a hill rather than a spike.
pub const MIN_RADIUS_M: f64 = 10.0;
/// Radius below which a terrain point's bump reads as a pointed cone rather than a hill,
/// metres (T-215). Smaller radii are allowed; the editor warns about them.
pub const POINTED_RADIUS_M: f64 = 100.0;
/// Largest radius a terrain point may have, metres: wider than any circuit.
pub const MAX_RADIUS_M: f64 = 2000.0;
/// Highest (or deepest, negated) a terrain point's bump may be, metres.
pub const MAX_TERRAIN_HEIGHT_M: f64 = 500.0;
/// Furthest a terrain point may be from the origin along either axis, metres. Far
/// beyond any layout; it only keeps the numbers sane.
pub const MAX_COORDINATE_M: f64 = 50_000.0;
/// Prefix of generated terrain point ids (`t1`, `t2`, ...), as in the design's JSON.
pub const TERRAIN_ID_PREFIX: &str = "t";
/// Radius a new terrain point gets when none is given, metres: the pointed limit, so a
/// new point is a smooth hill and draws no warning (T-215).
pub const DEFAULT_RADIUS_M: f64 = POINTED_RADIUS_M;
/// Height of the land's flat plane before any bump, metres (the design's `baseHeightM`).
pub const DEFAULT_BASE_HEIGHT_M: f64 = 0.0;

/// Why a terrain point is not usable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandformError {
    /// The position is not finite or lies beyond [`MAX_COORDINATE_M`].
    BadPosition,
    /// The height is not finite or beyond [`MAX_TERRAIN_HEIGHT_M`].
    BadHeight,
    /// The radius is not finite or outside [`MIN_RADIUS_M`]..=[`MAX_RADIUS_M`].
    BadRadius,
}

impl fmt::Display for LandformError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case, naming the limits.
        match self {
            Self::BadPosition => write!(
                f,
                "a terrain point must be within {MAX_COORDINATE_M} m of the origin"
            ),
            Self::BadHeight => write!(
                f,
                "a terrain point's height must be between -{MAX_TERRAIN_HEIGHT_M} m and {MAX_TERRAIN_HEIGHT_M} m"
            ),
            Self::BadRadius => write!(
                f,
                "a terrain point's radius must be between {MIN_RADIUS_M} m and {MAX_RADIUS_M} m"
            ),
        }
    }
}

impl std::error::Error for LandformError {}

/// One land terrain point. Field names are camelCase, matching the design's JSON
/// (`terrainPoints` in a `.stbtrack` save).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerrainPoint {
    /// Unique id within the document (`t1`, `t2`, ...).
    pub id: String,
    /// World X (east), metres.
    pub x: f64,
    /// World Z (south; the plan's north is `-z`), metres.
    pub z: f64,
    /// Height of the bump at the point, metres; negative makes a hollow.
    pub height_m: f64,
    /// Distance at which the bump has faded to nothing, metres.
    pub radius_m: f64,
}

impl TerrainPoint {
    /// The point's plan position (east, north), as layouts and areas use.
    #[must_use]
    pub fn plan(&self) -> PlanPoint {
        (self.x, -self.z)
    }

    /// Whether the radius is under [`POINTED_RADIUS_M`], so the bump is a pointed cone.
    #[must_use]
    pub fn is_pointed(&self) -> bool {
        // Step 1: compare against the shared limit (NaN is never "pointed").
        self.radius_m < POINTED_RADIUS_M
    }

    /// Checks every number is usable.
    ///
    /// # Errors
    /// The [`LandformError`] for the first bad value.
    pub fn check(&self) -> Result<(), LandformError> {
        // Range tests fail for NaN too, so they also catch non-finite values.
        let inside = |v: f64| (-MAX_COORDINATE_M..=MAX_COORDINATE_M).contains(&v);
        if !(inside(self.x) && inside(self.z)) {
            return Err(LandformError::BadPosition);
        }
        if !(-MAX_TERRAIN_HEIGHT_M..=MAX_TERRAIN_HEIGHT_M).contains(&self.height_m) {
            return Err(LandformError::BadHeight);
        }
        if !(MIN_RADIUS_M..=MAX_RADIUS_M).contains(&self.radius_m) {
            return Err(LandformError::BadRadius);
        }
        Ok(())
    }

    /// The bump's height at plan point `p`: the point's height times the falloff.
    #[must_use]
    pub fn bump_at(&self, p: PlanPoint) -> f64 {
        let (cx, cy) = self.plan();
        let distance = (p.0 - cx).hypot(p.1 - cy);
        self.height_m * falloff(distance / self.radius_m)
    }
}

/// The share of a bump's height left at `t` radii from its point: 1 at the point,
/// easing out with zero slope at both ends, 0 at and beyond one radius.
#[must_use]
pub fn falloff(t: f64) -> f64 {
    1.0 - smoothstep(t)
}

/// The natural ground: a flat plane (or the real ground imported from an elevation
/// file, T-058) plus every terrain point's bump, every terrain curve's ridge or valley,
/// and the generated relief when the track has it (T-042).
#[derive(Debug, Clone, PartialEq)]
pub struct Landform<'a> {
    /// Height of the flat plane, metres.
    pub base_m: f64,
    /// The terrain points, each already checked.
    pub points: &'a [TerrainPoint],
    /// The terrain curves' shapes, sampled once.
    pub curves: Vec<CurveShape>,
    /// The generated relief, already checked, or None for none.
    pub relief: Option<Relief>,
    /// The imported real ground, already checked, or None for the flat plane.
    pub imported: Option<&'a ImportedGround>,
}

impl<'a> Landform<'a> {
    /// The land of `points` on the default flat plane ([`DEFAULT_BASE_HEIGHT_M`]).
    #[must_use]
    pub fn new(points: &'a [TerrainPoint]) -> Self {
        Self {
            base_m: DEFAULT_BASE_HEIGHT_M,
            points,
            curves: Vec::new(),
            relief: None,
            imported: None,
        }
    }

    /// The land of `points` and `curves` (each already checked) on the default flat plane.
    #[must_use]
    pub fn with_curves(points: &'a [TerrainPoint], curves: &[TerrainCurve]) -> Self {
        Self {
            curves: curves.iter().map(CurveShape::new).collect(),
            ..Self::new(points)
        }
    }

    /// This land with the generated relief `relief` (already checked) added, or none.
    #[must_use]
    pub fn with_relief(self, relief: Option<Relief>) -> Self {
        Self { relief, ..self }
    }

    /// This land on the imported real ground `imported` (already checked), or on the
    /// flat plane for None.
    #[must_use]
    pub fn with_imported(self, imported: Option<&'a ImportedGround>) -> Self {
        Self { imported, ..self }
    }

    /// The lowest and highest the natural ground can be anywhere, metres: the base (or
    /// the imported ground's range) plus every hollow's depth and every hill's height
    /// (the bumps, curves and relief may all overlap).
    #[must_use]
    pub fn height_range(&self) -> (f64, f64) {
        let ranges = self.curves.iter().map(CurveShape::height_range);
        let (curve_low, curve_high) = ranges.fold((0.0, 0.0), |(l, h), (a, b)| (l + a, h + b));
        let low: f64 = self.points.iter().map(|t| t.height_m.min(0.0)).sum();
        let high: f64 = self.points.iter().map(|t| t.height_m.max(0.0)).sum();
        let relief = self.relief.as_ref().map_or(0.0, Relief::bound_m);
        let (base_low, base_high) = self
            .imported
            .map_or((0.0, 0.0), ImportedGround::height_range);
        (
            self.base_m + base_low + low + curve_low - relief,
            self.base_m + base_high + high + curve_high + relief,
        )
    }

    /// The natural ground's height at plan point `p`, metres.
    #[must_use]
    pub fn height_at(&self, p: PlanPoint) -> f64 {
        // Only points and curves that reach `p` add anything.
        let points: f64 = self.points.iter().map(|t| t.bump_at(p)).sum();
        let curves: f64 = self.curves.iter().map(|c| c.bump_at(p)).sum();
        let relief = self.relief.as_ref().map_or(0.0, |r| r.height_at(p));
        let imported = self.imported.map_or(0.0, |g| g.height_at(p));
        self.base_m + imported + points + curves + relief
    }
}

/// Checks a list of terrain points: at most [`MAX_TERRAIN_POINTS`], unique non-empty
/// ids, and every point's numbers usable.
///
/// # Errors
/// A message saying what is wrong, for the editor to show.
pub fn check_points(points: &[TerrainPoint]) -> Result<(), String> {
    // Count, then ids, then each point's numbers.
    if points.len() > MAX_TERRAIN_POINTS {
        return Err(format!(
            "a track can have at most {MAX_TERRAIN_POINTS} terrain points"
        ));
    }
    let mut ids: Vec<&str> = points.iter().map(|p| p.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() != points.len() || ids.contains(&"") {
        return Err("terrain points need unique, non-empty ids".to_owned());
    }
    points
        .iter()
        .try_for_each(TerrainPoint::check)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests;
