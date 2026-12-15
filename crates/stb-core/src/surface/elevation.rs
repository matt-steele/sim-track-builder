//! The elevation baseline: edge heights along the lap through the elevation points.

use super::pchip::{CurveError, Ends, MonotoneCubic};
use super::{LapRange, RoadSurface, Section, SurfaceEdit};

/// Anchors either side of an edited one whose curve segments can change: a
/// knot's slope depends on its neighbours, and a segment on both its knots' slopes.
const DIRTY_REACH: usize = 2;

/// An elevation point resolved to a plan distance: both edge heights at `s`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElevationAnchor {
    /// Plan distance along the lap, metres.
    pub s: f64,
    /// Left edge height, metres.
    pub left_m: f64,
    /// Right edge height, metres.
    pub right_m: f64,
}

impl ElevationAnchor {
    /// An anchor at `s` with both edges at `height_m` (a linked point).
    #[must_use]
    pub const fn level(s: f64, height_m: f64) -> Self {
        Self {
            s,
            left_m: height_m,
            right_m: height_m,
        }
    }
}

/// Edge heights along the lap: each edge is a monotone cubic through the anchors,
/// so a crest is never higher than the point that sets it. With no anchors the
/// road is level at 0 m; with one it is level at that point's heights.
#[derive(Debug, Clone, PartialEq)]
pub struct ElevationBaseline {
    /// The anchors in lap order.
    anchors: Vec<ElevationAnchor>,
    /// Left and right edge curves, or `None` with no anchors.
    curves: Option<(MonotoneCubic, MonotoneCubic)>,
    /// Closed lap or open section.
    ends: Ends,
}

impl ElevationBaseline {
    /// A baseline through `anchors` (any order). `ends` is
    /// [`Ends::Periodic`] with the lap length for a closed circuit, or [`Ends::Clamped`].
    ///
    /// # Errors
    /// [`CurveError`] for a non-finite anchor, two anchors at one place, or an
    /// anchor outside a closed lap.
    pub fn new(anchors: &[ElevationAnchor], ends: Ends) -> Result<Self, CurveError> {
        // Keep the anchors in lap order, so indices in edits match the curve's knots.
        let mut anchors = anchors.to_vec();
        anchors.sort_by(|a, b| a.s.total_cmp(&b.s));
        let curves = if anchors.is_empty() {
            None
        } else {
            let left: Vec<_> = anchors.iter().map(|a| (a.s, a.left_m)).collect();
            let right: Vec<_> = anchors.iter().map(|a| (a.s, a.right_m)).collect();
            Some((
                MonotoneCubic::new(&left, ends)?,
                MonotoneCubic::new(&right, ends)?,
            ))
        };
        Ok(Self {
            anchors,
            curves,
            ends,
        })
    }

    /// The anchors in lap order.
    #[must_use]
    pub fn anchors(&self) -> &[ElevationAnchor] {
        &self.anchors
    }

    /// The stretch from `DIRTY_REACH` anchors before `index` to as many after,
    /// wrapping on a closed lap and running to the ends of an open section.
    fn reach(&self, index: usize) -> LapRange {
        // Few enough anchors that every segment depends on the edited one.
        let n = self.anchors.len();
        match self.ends {
            Ends::Periodic { .. } if n <= 2 * DIRTY_REACH => LapRange::Whole,
            Ends::Periodic { .. } => LapRange::Span {
                from: self.anchors[(index + n - DIRTY_REACH) % n].s,
                to: self.anchors[(index + DIRTY_REACH) % n].s,
            },
            // An open section holds its end heights, so editing near an end changes everything beyond it.
            Ends::Clamped => LapRange::Span {
                from: index
                    .checked_sub(DIRTY_REACH)
                    .map_or(f64::NEG_INFINITY, |k| self.anchors[k].s),
                to: self
                    .anchors
                    .get(index + DIRTY_REACH)
                    .map_or(f64::INFINITY, |a| a.s),
            },
        }
    }
}

impl RoadSurface for ElevationBaseline {
    /// Both edge curves at `s`, or level at 0 m with no anchors.
    fn section(&self, s: f64) -> Section {
        self.curves
            .as_ref()
            .map_or_else(Section::default, |(l, r)| Section {
                left_m: l.value(s),
                right_m: r.value(s),
            })
    }

    /// Both edge curves' slopes at `s`.
    fn section_slope(&self, s: f64) -> Section {
        self.curves
            .as_ref()
            .map_or_else(Section::default, |(l, r)| Section {
                left_m: l.slope(s),
                right_m: r.slope(s),
            })
    }

    /// Anchors `k - 2` to `k + 2` for anchor `k`; nothing for an index past the end.
    fn dirty_range(&self, edit: SurfaceEdit) -> LapRange {
        // Only elevation edits touch this surface.
        let SurfaceEdit::Elevation(index) = edit;
        if index >= self.anchors.len() {
            return LapRange::Empty;
        }
        self.reach(index)
    }
}

#[cfg(test)]
mod tests;
