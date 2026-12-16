//! The racing line: a port of the legacy racing-line-simulator's line generator
//! (the web app's `src/core/line`), LINE-1 to LINE-5.
//!
//! Outside-inside-outside placement points go on every corner (entry, apex, exit),
//! corners joined by short straights share one entry and exit, opposite corners with no
//! room between them drop the points that would zig-zag, and the path solver finds the minimum-curvature line through
//! every point inside the usable width. The user's moves, removals and added points
//! re-run the same solver, so the line always stays smooth and on the track.
//! [`LineGenerator`] is the interface; [`WidestArcLine`] the implementation.

mod ai;
mod banded;
mod bspline;
mod contract;
mod control_points;
mod generator;
mod handles;
mod looping;
mod min_curvature;
mod path_solver;
mod profile;
mod room;
mod rows;
#[cfg(test)]
mod test_support;
mod widest_arc;

pub use ai::{ai_centreline, ai_centreline_on, ai_open_centreline_on};
pub use contract::{
    AddedPoint, HandleEdit, HandleEdits, HandleKind, LineGenerator, LineHandle, LineInput,
    LinePoint, RacingLine,
};
pub use generator::{OUTPUT_STEP_M, WidestArcLine};
pub use handles::MIN_HANDLE_GAP_M;
pub use room::{ADDABLE_KINDS, NEIGHBOUR_GAP_M, point_room};

use crate::layout::Pose;

/// How far the line's centre stays from each track edge, metres: half a typical GT car's
/// width (about 1.9 m) plus a small gap. The track builder has no car, so it uses one fixed
/// margin, as the web app does.
pub const DEFAULT_EDGE_MARGIN_M: f64 = 1.05;
use min_curvature::CurvatureProblem;
use rows::LineRows;

/// Maps centreline distances to evenly spaced control rows.
#[derive(Debug, Clone, Copy, PartialEq)]
struct RowIndex {
    /// Centreline distance of the last row, metres.
    total: f64,
    /// Index of the last row.
    last: usize,
}

impl RowIndex {
    /// The index of `rows`, which must be evenly spaced from 0.
    fn of(rows: &LineRows) -> Self {
        let last = rows.track_s.len() - 1;
        Self {
            total: rows.track_s[last],
            last,
        }
    }

    /// The row position of distance `s`, rounded half up as JavaScript's `Math.round` does.
    fn position(&self, s: f64) -> f64 {
        (s / self.total * self.last as f64 + 0.5).floor()
    }

    /// The row nearest distance `s`, clamped to the rows.
    fn nearest(&self, s: f64) -> usize {
        self.position(s).clamp(0.0, self.last as f64) as usize
    }

    /// The row nearest distance `s`, or `None` when it lies off the track.
    fn on_track(&self, s: f64) -> Option<usize> {
        let j = self.position(s);
        (0.0..=self.last as f64).contains(&j).then_some(j as usize)
    }
}

/// A curvature problem's centreline positions and left normals from row poses; other fields empty.
fn problem_rows(poses: &[Pose]) -> CurvatureProblem {
    // The left normal is the heading turned 90° counter-clockwise: (-sin, cos).
    CurvatureProblem {
        cx: poses.iter().map(|p| p.x).collect(),
        cy: poses.iter().map(|p| p.y).collect(),
        nx: poses.iter().map(|p| -p.heading.sin()).collect(),
        ny: poses.iter().map(|p| p.heading.cos()).collect(),
        ..CurvatureProblem::default()
    }
}

#[cfg(test)]
mod tests;
