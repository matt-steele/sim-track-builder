//! Simplifying a drivable area's boundary (T-130): a verge band is planned with a
//! point every 8 m or so, far more than a straight stretch needs. Simplify drops
//! every boundary point whose removal keeps the boundary within
//! [`SIMPLIFY_TOLERANCE_M`] of where it was, so a band along a straight keeps only
//! its two ends and a band round a corner keeps the points that shape it. Points
//! with a height offset, and their neighbours, are always kept, so heights never
//! change.

use super::document::{Document, EditError};
use super::state::Editor;
use crate::ground::{
    GroundVertex, RunoffArea, SIMPLIFY_FLAT_M, SIMPLIFY_MIN_POINTS, SIMPLIFY_TOLERANCE_M,
    max_deviation_m,
};
use crate::layout::{Layout, PlanPoint};

/// The error for an area that cannot be measured (it does not build, or the track
/// has no road heights yet).
fn unmeasurable() -> EditError {
    EditError::BadField("this area does not build, so it cannot be simplified".to_owned())
}

/// Whether point `i` of `area` can be dropped without touching heights: it and its
/// neighbours have no height offset, and enough points remain.
fn removable(area: &RunoffArea, i: usize) -> bool {
    let flat = |j: usize| area.points[j].height_offset_m.abs() <= SIMPLIFY_FLAT_M;
    let near = i.saturating_sub(1)..=(i + 1).min(area.points.len() - 1);
    area.points.len() > SIMPLIFY_MIN_POINTS && near.into_iter().all(flat)
}

impl Document {
    /// The boundary of `area` on the ground in plan, or an error when it does not build.
    fn outer_plan(&self, area: &RunoffArea, layout: &Layout) -> Result<Vec<PlanPoint>, EditError> {
        let built = self.area_outline(area, layout).ok_or_else(unmeasurable)?;
        let built = built.map_err(|_| unmeasurable())?;
        Ok(built.outer.iter().map(GroundVertex::plan).collect())
    }

    /// Drops every boundary point of area `id` that the boundary does not need (see
    /// the module notes) and returns how many went; an area that is already as simple
    /// as it can be is left alone.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or an area that does not build.
    pub fn simplify_runoff(&mut self, id: &str, layout: &Layout) -> Result<usize, EditError> {
        // Step 1: the boundary as it is, which every trial is compared with.
        let index = self.area_index(id)?;
        let mut area = self.runoff[index].clone();
        let reference = self.outer_plan(&area, layout)?;
        // Step 2: try dropping each point in turn, keeping a drop that stays close and builds.
        // A drop can free another, so go round again until a whole pass drops nothing.
        let before = area.points.len();
        let mut dropped = true;
        while dropped {
            dropped = false;
            let mut i = 0;
            while i < area.points.len() {
                let mut trial = area.clone();
                if removable(&area, i) {
                    trial.points.remove(i);
                }
                let kept = trial.points.len() < area.points.len()
                    && self
                        .outer_plan(&trial, layout)
                        .is_ok_and(|p| max_deviation_m(&reference, &p) <= SIMPLIFY_TOLERANCE_M);
                if kept {
                    area = trial;
                    dropped = true;
                } else {
                    i += 1;
                }
            }
        }
        // Step 3: keep the result only when something went.
        let removed = before - area.points.len();
        if removed > 0 {
            self.runoff[index] = area;
        }
        Ok(removed)
    }
}

impl Editor {
    /// Simplifies area `id`'s boundary and returns how many points went; one undo
    /// step, or none when nothing went.
    ///
    /// # Errors
    /// See [`Document::simplify_runoff`].
    pub fn simplify_runoff(&mut self, id: &str, now_ms: u64) -> Result<usize, EditError> {
        self.apply_surface(None, now_ms, |d, layout| d.simplify_runoff(id, layout))
    }
}

#[cfg(test)]
mod tests;
