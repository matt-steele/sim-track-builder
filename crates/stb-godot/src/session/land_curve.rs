//! Terrain curves as the UI sees and edits them: each curve's points and the smooth line
//! through them on the map, its flat top and falloff; picking a point or a place on a
//! line under the pointer; and the edits, each an undo step with drags merged. Map
//! positions are world `x`, `z`, which is exactly how curves are stored. Each curve's
//! line is kept while its points stay the same, so a redraw or a pick during a drag
//! samples only the curve being dragged.

use stb_core::ground::{
    CURVE_STEP_M, CurvePoint, DEFAULT_CURVE_FALLOFF_M, DEFAULT_TOP_WIDTH_M, TerrainCurve,
    smooth_curve,
};
use stb_core::layout::PlanPoint;

use super::{NEW_POINT_HEIGHT_M, Session, describe_error};
use crate::memo_set::MemoSet;

/// A curve's smooth line and the line sample each of its points sits on.
type Line = (Vec<PlanPoint>, Vec<usize>);

/// Each curve's line, keyed by the curve's points.
pub(super) type CurveLines = MemoSet<Vec<CurvePoint>, Line>;

/// One terrain curve for the map and the inspector.
#[derive(Debug, Clone, PartialEq)]
pub struct LandCurveView {
    /// The curve's id.
    pub id: String,
    /// 1-based number in the order the curves were drawn, for labels.
    pub number: usize,
    /// Map position (world `x`, `z`) of each point, metres.
    pub points: Vec<[f32; 2]>,
    /// Each point's height, metres.
    pub heights: Vec<f64>,
    /// The smooth line through the points on the map, about [`CURVE_STEP_M`] apart.
    pub line: Vec<[f32; 2]>,
    /// The flat top's width, metres.
    pub top_width_m: f64,
    /// The falloff width, metres.
    pub falloff_m: f64,
}

/// A map position (world `x`, `z`) as a plan point (east, north).
fn plan(at: [f64; 2]) -> PlanPoint {
    (at[0], -at[1])
}

/// A plan point as a map position for drawing.
fn to_map(p: PlanPoint) -> [f32; 2] {
    [p.0 as f32, (-p.1) as f32]
}

/// The smooth line through `points`, and the line sample each point sits on.
fn line_of(points: &[CurvePoint]) -> Line {
    let knots: Vec<PlanPoint> = points.iter().map(CurvePoint::plan).collect();
    smooth_curve(&knots, CURVE_STEP_M)
}

/// The view of `curve`, numbered `number`, whose line is `line`.
fn view(curve: &TerrainCurve, number: usize, line: &[PlanPoint]) -> LandCurveView {
    LandCurveView {
        id: curve.id.clone(),
        number,
        points: curve.points.iter().map(|p| to_map(p.plan())).collect(),
        heights: curve.points.iter().map(|p| p.height_m).collect(),
        line: line.iter().copied().map(to_map).collect(),
        top_width_m: curve.top_width_m,
        falloff_m: curve.falloff_m,
    }
}

/// Where along a curve of `count` points with line `line` plan point `p` is nearest,
/// within `reach_m`: the distance and the index a point inserted there takes (after
/// the point before it).
fn nearest_insert(
    (line, at_knot): &Line,
    count: usize,
    p: PlanPoint,
    reach_m: f64,
) -> Option<(f64, usize)> {
    // Step 1: the nearest line sample in reach.
    let (sample, distance) = line
        .iter()
        .enumerate()
        .map(|(i, q)| (i, (q.0 - p.0).hypot(q.1 - p.1)))
        .filter(|(_, d)| *d <= reach_m)
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    // Step 2: the new point goes after every point at or before that sample.
    let before = at_knot.iter().filter(|&&k| k <= sample).count();
    Some((distance, before.clamp(1, count)))
}

impl Session {
    /// Each terrain curve's line, in order: kept ones for curves whose points are
    /// unchanged, new ones for the rest.
    fn curve_lines(&self) -> Vec<Line> {
        let curves = self.editor.document().terrain_curves();
        let keys = curves.iter().map(|c| c.points.clone()).collect();
        self.curve_lines.get_all(keys, |new| {
            new.iter().map(|points| line_of(points)).collect()
        })
    }

    /// Every terrain curve, in the order they were drawn.
    #[must_use]
    pub fn land_curves(&self) -> Vec<LandCurveView> {
        let curves = self.editor.document().terrain_curves();
        let lines = self.curve_lines();
        curves
            .iter()
            .zip(&lines)
            .enumerate()
            .map(|(i, (c, line))| view(c, i + 1, &line.0))
            .collect()
    }

    /// The curve and index of the curve point nearest map position `at`, within `radius_m`.
    #[must_use]
    pub fn land_curve_point_at(&self, at: [f64; 2], radius_m: f64) -> Option<(String, usize)> {
        // Every point of every curve; the nearest one in reach wins.
        let curves = self.editor.document().terrain_curves();
        let points = curves.iter().flat_map(|c| {
            c.points
                .iter()
                .enumerate()
                .map(move |(i, p)| ((p.x - at[0]).hypot(p.z - at[1]), (c.id.clone(), i)))
        });
        points
            .filter(|(d, _)| *d <= radius_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, hit)| hit)
    }

    /// The curve whose line passes within `radius_m` of map position `at`, and the index a
    /// point inserted there would take.
    #[must_use]
    pub fn land_curve_line_at(&self, at: [f64; 2], radius_m: f64) -> Option<(String, usize)> {
        // The nearest line in reach wins.
        let curves = self.editor.document().terrain_curves();
        let lines = self.curve_lines();
        curves
            .iter()
            .zip(&lines)
            .filter_map(|(c, line)| {
                let (d, index) = nearest_insert(line, c.points.len(), plan(at), radius_m)?;
                Some((d, (c.id.clone(), index)))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, hit)| hit)
    }

    /// Starts a terrain curve at map position `at`, [`NEW_POINT_HEIGHT_M`] high with the
    /// default flat top and falloff; returns its id.
    ///
    /// # Errors
    /// A refused edit (too many curves, a position out of range), as text.
    pub fn add_land_curve_at(&mut self, at: [f64; 2]) -> Result<String, String> {
        let now = self.now();
        let first = CurvePoint {
            x: at[0],
            z: at[1],
            height_m: NEW_POINT_HEIGHT_M,
        };
        self.editor
            .add_terrain_curve(first, (DEFAULT_TOP_WIDTH_M, DEFAULT_CURVE_FALLOFF_M), now)
            .map_err(describe_error)
    }

    /// Inserts a point into curve `id` at map position `at` before point `index` (the
    /// point count adds it at the end). It takes the height of its neighbours (their
    /// mean between two), so the land does not jump. Returns the index it took.
    ///
    /// # Errors
    /// An unknown curve, an index past the end, or a point the curve refuses, as text.
    pub fn insert_land_curve_point(
        &mut self,
        id: &str,
        index: usize,
        at: [f64; 2],
    ) -> Result<usize, String> {
        // Step 1: the neighbours' height.
        let curves = self.editor.document().terrain_curves();
        let curve = curves.iter().find(|c| c.id == id);
        let heights: Vec<f64> = curve
            .and_then(|c| {
                let end = index.checked_add(1)?.min(c.points.len());
                let start = index.saturating_sub(1).min(end);
                Some(c.points[start..end].iter().map(|p| p.height_m).collect())
            })
            .unwrap_or_default();
        let height_m = if heights.is_empty() {
            NEW_POINT_HEIGHT_M
        } else {
            heights.iter().sum::<f64>() / heights.len() as f64
        };
        // Step 2: the edit.
        let now = self.now();
        let point = CurvePoint {
            x: at[0],
            z: at[1],
            height_m,
        };
        self.editor
            .insert_curve_point(id, index, point, now)
            .map_err(describe_error)?;
        Ok(index)
    }

    /// Moves point `index` of curve `id` to map position `at`. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown curve or point, or a position the curve refuses, as text.
    pub fn move_land_curve_point(
        &mut self,
        id: &str,
        index: usize,
        at: [f64; 2],
    ) -> Result<(), String> {
        let now = self.now();
        self.editor
            .move_curve_point(id, index, (at[0], at[1]), now)
            .map_err(describe_error)
    }

    /// Sets the height of point `index` of curve `id`. One slider drag is one undo step.
    ///
    /// # Errors
    /// An unknown curve or point, or a height out of range, as text.
    pub fn set_land_curve_height(
        &mut self,
        id: &str,
        index: usize,
        height_m: f64,
    ) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_curve_point_height(id, index, height_m, now)
            .map_err(describe_error)
    }

    /// Removes point `index` of curve `id`.
    ///
    /// # Errors
    /// An unknown curve or point, the curve's only point, or neighbours left too close, as text.
    pub fn remove_land_curve_point(&mut self, id: &str, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_curve_point(id, index, now)
            .map_err(describe_error)
    }

    /// Sets curve `id`'s flat top and falloff widths, metres. One slider drag is one step.
    ///
    /// # Errors
    /// An unknown curve or a width out of range, as text.
    pub fn set_land_curve_shape(
        &mut self,
        id: &str,
        top_width_m: f64,
        falloff_m: f64,
    ) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_curve_shape(id, (top_width_m, falloff_m), now)
            .map_err(describe_error)
    }

    /// Removes terrain curve `id`.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn remove_land_curve(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_terrain_curve(id, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
