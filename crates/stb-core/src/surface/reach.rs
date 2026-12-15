//! Which stretch of the lap an edited anchor can change, shared by every curve
//! along the lap (the elevation baseline and the profile blend).

use super::LapRange;
use super::pchip::Ends;

/// Anchors either side of an edited one whose curve segments can change: a
/// knot's slope depends on its neighbours, and a segment on both its knots' slopes.
pub const DIRTY_REACH: usize = 2;

/// The stretch from [`DIRTY_REACH`] anchors before `index` to as many after, for
/// anchors at plan distances `positions` (in lap order). Wraps on a closed lap and
/// runs to the ends of an open section; [`LapRange::Empty`] for an index past the end.
#[must_use]
pub fn anchor_reach(positions: &[f64], index: usize, ends: Ends) -> LapRange {
    // An index past the end names no anchor, so nothing changed.
    let n = positions.len();
    if index >= n {
        return LapRange::Empty;
    }
    match ends {
        // Few enough anchors that every segment depends on the edited one.
        Ends::Periodic { .. } if n <= 2 * DIRTY_REACH => LapRange::Whole,
        Ends::Periodic { .. } => LapRange::Span {
            from: positions[(index + n - DIRTY_REACH) % n],
            to: positions[(index + DIRTY_REACH) % n],
        },
        // An open section holds its end values, so editing near an end changes everything beyond it.
        Ends::Clamped | Ends::Open => LapRange::Span {
            from: index
                .checked_sub(DIRTY_REACH)
                .map_or(f64::NEG_INFINITY, |k| positions[k]),
            to: positions
                .get(index + DIRTY_REACH)
                .copied()
                .unwrap_or(f64::INFINITY),
        },
    }
}

#[cfg(test)]
mod tests;
