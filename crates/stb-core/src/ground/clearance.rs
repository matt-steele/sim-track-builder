//! How far beyond each road edge the areas reach, all round the lap, measured from
//! the outer edge of any kerb there. The export's fixed grass bands start past the
//! kerbs and give way to the areas by this much, so the three never lie on top of
//! each other (land terrain replaces the bands later, in L 2/4).

use super::outline::AreaOutline;
use crate::kerb::KerbBands;
use crate::layout::Layout;
use crate::pit::Side;

/// Spacing of the clearance samples along the lap, metres (as the export's road frames).
pub const CLEARANCE_STEP_M: f64 = 1.0;

/// Metres beyond each road edge covered by areas, sampled every `step_m` from the
/// lap's start. Zero where there is no area.
#[derive(Debug, Clone, PartialEq)]
pub struct Clearance {
    /// Spacing of the samples, metres.
    pub step_m: f64,
    /// Beyond the left edge, per sample.
    pub left: Vec<f64>,
    /// Beyond the right edge, per sample.
    pub right: Vec<f64>,
}

impl Clearance {
    /// No clearance anywhere on a lap of `lap_m` metres.
    #[must_use]
    pub fn none(lap_m: f64) -> Self {
        let count = (lap_m / CLEARANCE_STEP_M).ceil().max(1.0) as usize;
        Self {
            step_m: CLEARANCE_STEP_M,
            left: vec![0.0; count],
            right: vec![0.0; count],
        }
    }

    /// The sample index nearest lap distance `s`, wrapping round the lap.
    fn index(&self, s: f64) -> usize {
        let count = self.left.len() as i64;
        ((s / self.step_m).round() as i64).rem_euclid(count) as usize
    }

    /// Metres covered beyond the left (`left == true`) or right edge at lap distance `s`.
    #[must_use]
    pub fn at(&self, left: bool, s: f64) -> f64 {
        let i = self.index(s);
        if left { self.left[i] } else { self.right[i] }
    }

    /// The same clearance measured from a start line `start_s` metres round the lap,
    /// as the export restarts the lap at its start/finish line.
    #[must_use]
    pub fn starting_at(&self, start_s: f64) -> Self {
        let shift = self.index(start_s);
        let rotate = |v: &[f64]| {
            let mut out = v.to_vec();
            out.rotate_left(shift);
            out
        };
        Self {
            step_m: self.step_m,
            left: rotate(&self.left),
            right: rotate(&self.right),
        }
    }

    /// Raises the samples between lap distances `from` and `to` (either order, `to`
    /// may pass the lap's end) to at least the straight line from `start_m` to `end_m`.
    fn raise(&mut self, left: bool, (from, start_m): (f64, f64), (to, end_m): (f64, f64)) {
        let (lo, hi) = if from <= to { (from, to) } else { (to, from) };
        let first = (lo / self.step_m).ceil() as i64;
        let last = (hi / self.step_m).floor() as i64;
        for k in first..=last {
            let along = k as f64 * self.step_m;
            let share = if hi > lo {
                (along - from) / (to - from)
            } else {
                0.0
            };
            let value = start_m + (end_m - start_m) * share.clamp(0.0, 1.0);
            let index = self.index(along);
            let slot = if left {
                &mut self.left[index]
            } else {
                &mut self.right[index]
            };
            *slot = slot.max(value);
        }
    }
}

/// Where a boundary sample lies: its lap distance, and how far beyond the kerbs'
/// outer edge on the area's side (`None` when it lies on the other side of the road).
fn beyond(
    layout: &Layout,
    kerbs: &KerbBands,
    (x, y): (f64, f64),
    left: bool,
) -> Option<(f64, f64)> {
    let (s, offset) = layout.position_of(x, y, None);
    let on_side = if left { offset > 0.0 } else { offset < 0.0 };
    let side = if left { Side::Left } else { Side::Right };
    on_side.then(|| {
        let edge = layout.track_at(s).half_width + kerbs.width_at(side, s);
        (s, (offset.abs() - edge).max(0.0))
    })
}

/// The clearance of `outlines` on the closed `layout` with its `kerbs` (measured from
/// the layout's start). Each area's side is read from where its seam lies. Grass
/// areas count too: a band under a raised grass area would show through it.
#[must_use]
pub fn clearance(outlines: &[AreaOutline], layout: &Layout, kerbs: &KerbBands) -> Clearance {
    let mut out = Clearance::none(layout.length_m);
    let lap = layout.length_m;
    for area in outlines {
        // The seam's middle says which side of the road the area is on.
        let middle = area.seam[area.seam.len() / 2];
        let left = layout.position_of(middle.x, middle.y, None).1 > 0.0;
        let samples: Vec<(f64, f64)> = area
            .outer
            .iter()
            .filter_map(|v| beyond(layout, kerbs, (v.x, v.y), left))
            .collect();
        for pair in samples.windows(2) {
            // A step of more than half a lap runs through the start line.
            let (a, mut b) = (pair[0], pair[1]);
            if b.0 - a.0 > lap / 2.0 {
                b.0 -= lap;
            } else if a.0 - b.0 > lap / 2.0 {
                b.0 += lap;
            }
            out.raise(left, a, b);
        }
    }
    out
}

#[cfg(test)]
mod tests;
