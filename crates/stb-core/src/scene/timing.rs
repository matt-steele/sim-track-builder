//! The timing gate dummies AC reads (T-024): `AC_TIME_0_L` and `AC_TIME_0_R` on the
//! start/finish line, then one pair per sector line, numbered in lap order. Each
//! marker sits just outside its road edge, facing along the track.

use super::markers::{marker, placed};
use crate::kn5::Node;
use crate::track::Centreline;

/// How far timing gate markers sit outside the road edge, metres.
pub const GATE_MARGIN_M: f64 = 1.0;

/// The timing gate nodes for a lap whose timing line is `origin_m` metres past the
/// export's start line (0 when the start line is also the timing line, T-140), with
/// sector lines at `sector_m` (metres past the timing line, in lap order, as
/// [`crate::timing::sector_distances`] gives them). Gate 0 is the timing line (the
/// start/finish line unless the track has a separate one); gate `n` is the `n`th
/// sector line. Two nodes per gate: left, then right.
#[must_use]
pub fn timing_gates(
    line: &Centreline,
    origin_m: f64,
    sector_m: &[f64],
    material: i32,
) -> Vec<Node> {
    // The timing line first, then each sector line, all measured round the lap.
    let lap_m = line.length();
    let distances = std::iter::once(0.0)
        .chain(sector_m.iter().copied())
        .map(|past| (origin_m + past).rem_euclid(lap_m));
    let mut nodes = Vec::with_capacity(2 * (sector_m.len() + 1));
    for (gate, distance) in distances.enumerate() {
        // Each side's marker stands a margin beyond that side's road edge.
        let frame = line.sample_at(distance);
        for (suffix, lateral) in [
            ("L", frame.half_width_left + GATE_MARGIN_M),
            ("R", -(frame.half_width_right + GATE_MARGIN_M)),
        ] {
            let at = placed(line, distance, lateral);
            nodes.push(marker(&format!("AC_TIME_{gate}_{suffix}"), &at, material));
        }
    }
    nodes
}

#[cfg(test)]
mod tests;
