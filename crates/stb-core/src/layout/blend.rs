//! Fades track width across element joins so the edges stay continuous (TRK-1, TRK-2).

use super::shapes::smootherstep;
use super::table::Table;

/// Distance over which a width step at a join is faded, metres.
pub const WIDTH_BLEND_M: f64 = 10.0;

/// An element table placed on the track at `start_s` metres.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Placed {
    /// The fine table.
    pub table: Table,
    /// Centreline distance where the element starts, metres.
    pub start_s: f64,
}

/// Adds each join's fading width step to the elements after it, in place.
pub(super) fn blend_width_joins(placed: &mut [Placed]) {
    // Step at each join: previous element's own end half width minus the next one's start.
    let joins: Vec<(f64, f64)> = placed
        .windows(2)
        .map(|w| {
            let prev = &w[0].table;
            (
                w[1].start_s,
                prev.half_width[prev.steps] - w[1].table.half_width[0],
            )
        })
        .collect();
    for p in placed.iter_mut() {
        let active: Vec<(f64, f64)> = joins
            .iter()
            .copied()
            .filter(|&(s, jump)| s <= p.start_s && s + WIDTH_BLEND_M > p.start_s && jump != 0.0)
            .collect();
        if active.is_empty() {
            continue;
        }
        let t = &mut p.table;
        for i in 0..=t.steps {
            let s = p.start_s + i as f64 / t.steps as f64 * t.length_m;
            let extra: f64 = active
                .iter()
                .map(|&(js, jump)| jump * (1.0 - smootherstep((s - js) / WIDTH_BLEND_M)))
                .sum();
            t.half_width[i] += extra;
        }
    }
}

#[cfg(test)]
mod tests;
