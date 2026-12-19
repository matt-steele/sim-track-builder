//! A wall placed by map points (T-278): a polyline on the plan that is not tied to the
//! road edge. It has no station, side or gap, so editing, reversing or shortening the
//! road never moves or invalidates it; it stands wherever it was drawn.
//!
//! Points are world metres like a structure's centre (`x` east, `z` south, so the
//! plan's north is `-z`). The wall is centred on the line, as thick as its kind.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::path::{WALL_STEP_M, WallSection};
use super::spec::{MAX_HEIGHT_M, MIN_HEIGHT_M, WallError, WallKind};
use crate::math::Vec3;

/// Most free walls one track may have, which bounds memory and export time.
pub const MAX_FREE_WALLS: usize = 128;
/// Most points one free wall may have.
pub const MAX_FREE_POINTS: usize = 64;
/// Fewest points that make a wall: one segment.
pub const MIN_FREE_POINTS: usize = 2;
/// Closest two neighbouring points may be, metres; shorter segments are not walls.
pub const MIN_FREE_SEGMENT_M: f64 = 1.0;
/// Furthest a point may lie from the plan's origin on either axis, metres.
pub const MAX_FREE_COORD_M: f64 = 100_000.0;
/// Prefix of free wall ids (`f1`, `f2`, ...).
pub const FREE_WALL_ID_PREFIX: &str = "f";

/// A point on the plan, world metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MapPoint {
    /// East, metres.
    pub x: f64,
    /// South, metres (the plan's north is `-z`).
    pub z: f64,
}

impl MapPoint {
    /// The point at world (`x`, `z`).
    #[must_use]
    pub fn new(x: f64, z: f64) -> Self {
        Self { x, z }
    }

    /// The distance to `other`, metres.
    #[must_use]
    pub fn distance(&self, other: &Self) -> f64 {
        (other.x - self.x).hypot(other.z - self.z)
    }
}

/// Why a free wall's line is not valid.
#[derive(Debug, Clone, PartialEq)]
pub enum FreeWallError {
    /// Fewer than [`MIN_FREE_POINTS`] points; holds how many there are.
    TooFewPoints(usize),
    /// More than [`MAX_FREE_POINTS`] points.
    TooManyPoints,
    /// A coordinate is not a number within [`MAX_FREE_COORD_M`].
    BadCoordinate,
    /// Two neighbouring points are closer than [`MIN_FREE_SEGMENT_M`].
    PointsTooClose,
}

impl fmt::Display for FreeWallError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewPoints(n) => write!(
                f,
                "a wall drawn on the map needs at least {MIN_FREE_POINTS} points, not {n}"
            ),
            Self::TooManyPoints => {
                write!(f, "a wall can have at most {MAX_FREE_POINTS} map points")
            }
            Self::BadCoordinate => {
                write!(
                    f,
                    "map points must lie within {MAX_FREE_COORD_M} m of the origin"
                )
            }
            Self::PointsTooClose => write!(
                f,
                "neighbouring map points must be at least {MIN_FREE_SEGMENT_M} m apart"
            ),
        }
    }
}

/// A wall, barrier or fence drawn on the map, anywhere.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeWall {
    /// Unique id among the free walls (`f1`, `f2`, ...).
    pub id: String,
    /// What it is.
    pub kind: WallKind,
    /// Height above the ground, metres.
    pub height_m: f64,
    /// The line it follows, in drawing order.
    pub points: Vec<MapPoint>,
}

impl FreeWall {
    /// A wall of `kind` along `points`, at the kind's default height.
    #[must_use]
    pub fn new(id: &str, kind: WallKind, points: Vec<MapPoint>) -> Self {
        Self {
            id: id.to_owned(),
            kind,
            height_m: kind.default_height_m(),
            points,
        }
    }

    /// Checks the height and the line.
    ///
    /// # Errors
    /// [`WallError::BadHeight`] or [`WallError::Free`] for the first fault found.
    pub fn check(&self) -> Result<(), WallError> {
        // NaN fails every range test, so `contains` catches it too.
        if !(MIN_HEIGHT_M..=MAX_HEIGHT_M).contains(&self.height_m) {
            return Err(WallError::BadHeight(self.height_m));
        }
        check_line(&self.points).map_err(WallError::Free)
    }

    /// The line's length, metres.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.points.windows(2).map(|w| w[0].distance(&w[1])).sum()
    }

    /// Cross-sections along the line, at most [`WALL_STEP_M`] apart and at every
    /// corner, at the ground height zero (the scene stands them on the real ground).
    #[must_use]
    pub fn sections(&self) -> Vec<WallSection> {
        let half = self.kind.thickness_m() / 2.0;
        let mut sections: Vec<WallSection> = Vec::new();
        // Step 1: each segment, with its points every step at most.
        for (i, pair) in self.points.windows(2).enumerate() {
            let (from, to) = (pair[0], pair[1]);
            let len = from.distance(&to);
            let count = (len / WALL_STEP_M).ceil().max(1.0) as usize;
            // Step 2: a segment's first point is the last one of the segment before.
            for k in usize::from(i > 0)..=count {
                let t = k as f64 / count as f64;
                let at = MapPoint::new(from.x + (to.x - from.x) * t, from.z + (to.z - from.z) * t);
                let normal = self.normal_at(i, k == 0, k == count);
                let (near, far) = (offset(&at, &normal, -half), offset(&at, &normal, half));
                let along_m = sections
                    .last()
                    .map_or(0.0, |prev| prev.along_m + (near - prev.near).length());
                sections.push(WallSection { near, far, along_m });
            }
        }
        sections
    }

    /// The unit normal (left of travel on the plan) in segment `i`, or the average of
    /// it and the neighbour's at a corner (`at_start`, `at_end`).
    fn normal_at(&self, i: usize, at_start: bool, at_end: bool) -> MapPoint {
        let own = segment_normal(&self.points[i], &self.points[i + 1]);
        let neighbour = if at_start && i > 0 {
            Some(segment_normal(&self.points[i - 1], &self.points[i]))
        } else if at_end && i + 2 < self.points.len() {
            Some(segment_normal(&self.points[i + 1], &self.points[i + 2]))
        } else {
            None
        };
        let Some(other) = neighbour else {
            return own;
        };
        // Step 1: the mean of both; a U-turn averages to nothing, so keep the own one.
        let mean = MapPoint::new(own.x + other.x, own.z + other.z);
        let len = mean.x.hypot(mean.z);
        if len < f64::EPSILON {
            own
        } else {
            MapPoint::new(mean.x / len, mean.z / len)
        }
    }
}

/// The unit vector left of travel from `from` to `to` on the plan (north is `-z`, so
/// left of an eastward line is north).
fn segment_normal(from: &MapPoint, to: &MapPoint) -> MapPoint {
    let len = from.distance(to).max(f64::EPSILON);
    MapPoint::new((to.z - from.z) / len, -(to.x - from.x) / len)
}

/// `at` moved `by` metres along `normal`, as a world point at height zero.
fn offset(at: &MapPoint, normal: &MapPoint, by: f64) -> Vec3 {
    Vec3::new(at.x + normal.x * by, 0.0, at.z + normal.z * by)
}

/// Checks a line's point count, coordinates and neighbouring gaps.
///
/// # Errors
/// The first [`FreeWallError`] found.
pub fn check_line(points: &[MapPoint]) -> Result<(), FreeWallError> {
    if points.len() < MIN_FREE_POINTS {
        return Err(FreeWallError::TooFewPoints(points.len()));
    }
    if points.len() > MAX_FREE_POINTS {
        return Err(FreeWallError::TooManyPoints);
    }
    // NaN fails the range test, so `contains` catches it too.
    let in_range = |v: f64| (-MAX_FREE_COORD_M..=MAX_FREE_COORD_M).contains(&v);
    if !points.iter().all(|p| in_range(p.x) && in_range(p.z)) {
        return Err(FreeWallError::BadCoordinate);
    }
    if points
        .windows(2)
        .any(|w| w[0].distance(&w[1]) < MIN_FREE_SEGMENT_M)
    {
        return Err(FreeWallError::PointsTooClose);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
