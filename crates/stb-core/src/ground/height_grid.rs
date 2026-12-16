//! A regular grid of ground heights on the plan (T-058), read smoothly anywhere: the
//! real ground an elevation file gave, sampled once round the track.
//!
//! Heights are kept as 16-bit levels between the grid's lowest and highest height (about
//! 1.5 cm a level over 1,000 m), which halves the memory and is exactly what a save
//! holds, so a saved and reopened track builds the same ground. Between nodes the
//! height is a Catmull-Rom spline in both directions: it passes through every node and
//! has no creases along the grid lines, so a coarse file does not make faceted hills.
//! Past the grid's edge the edge heights carry on outwards.

use crate::layout::PlanPoint;

/// Levels a height is stored in.
pub const HEIGHT_LEVELS: u16 = u16::MAX;
/// Fewest nodes a side of a grid may have: the spline needs two.
pub const MIN_GRID_SIDE: usize = 2;
/// Most nodes one grid may have (2 MB of levels).
pub const MAX_GRID_NODES: usize = 1 << 20;
/// Most the spline can pass beyond the grid's range, as a share of the range: its
/// weights' sizes sum to at most 1.25 along each axis, 1.5625 over both, so a height
/// is within (1.5625 - 1) / 2 of the range past either end.
pub const SPLINE_OVERSHOOT_SHARE: f64 = 0.281_25;

/// A grid of heights on the plan.
#[derive(Debug, Clone, PartialEq)]
pub struct HeightGrid {
    /// Plan position (east, north) of node (0, 0), the south-west corner, metres.
    pub origin: PlanPoint,
    /// Distance between neighbouring nodes, metres.
    pub spacing_m: f64,
    /// Nodes west to east.
    pub cols: usize,
    /// Nodes south to north.
    pub rows: usize,
    /// Height of level 0, metres.
    pub low_m: f64,
    /// Height of one level, metres.
    pub step_m: f64,
    /// Each node's level, row by row from the south-west corner.
    pub levels: Vec<u16>,
}

/// Catmull-Rom weights of the four nodes round fraction `t` (0 to 1) between the middle two.
#[must_use]
pub fn catmull_rom_weights(t: f64) -> [f64; 4] {
    // The standard cubic Hermite basis with tangents from the neighbours.
    let (t2, t3) = (t * t, t * t * t);
    [
        0.5 * (-t3 + 2.0 * t2 - t),
        0.5 * (3.0 * t3 - 5.0 * t2 + 2.0),
        0.5 * (-3.0 * t3 + 4.0 * t2 + t),
        0.5 * (t3 - t2),
    ]
}

/// Quantises `heights` (all finite) into levels: returns the lowest height, the step
/// per level and the levels.
#[must_use]
pub fn quantise(heights: &[f32]) -> (f64, f64, Vec<u16>) {
    // The range, then each height's nearest level.
    let low = heights.iter().copied().fold(f32::INFINITY, f32::min);
    let high = heights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if heights.is_empty() {
        return (0.0, 0.0, Vec::new());
    }
    if high <= low {
        return (f64::from(low), 0.0, vec![0; heights.len()]);
    }
    let step = (f64::from(high) - f64::from(low)) / f64::from(HEIGHT_LEVELS);
    let levels = heights
        .iter()
        .map(|&h| ((f64::from(h) - f64::from(low)) / step).round() as u16)
        .collect();
    (f64::from(low), step, levels)
}

impl HeightGrid {
    /// A grid from row-by-row `heights` (all finite; `cols` times `rows` of them).
    #[must_use]
    pub fn from_heights(
        origin: PlanPoint,
        spacing_m: f64,
        (cols, rows): (usize, usize),
        heights: &[f32],
    ) -> Self {
        let (low_m, step_m, levels) = quantise(heights);
        Self {
            origin,
            spacing_m,
            cols,
            rows,
            low_m,
            step_m,
            levels,
        }
    }

    /// Checks the grid is usable: its size, spacing and position in range and the
    /// levels matching its size.
    ///
    /// # Errors
    /// A message saying what is wrong.
    pub fn check(&self, max_coordinate_m: f64, spacing_range: (f64, f64)) -> Result<(), String> {
        // Size, then spacing, then position and heights.
        let sides = self.cols >= MIN_GRID_SIDE && self.rows >= MIN_GRID_SIDE;
        let nodes = self.cols.checked_mul(self.rows);
        if !sides || nodes.is_none_or(|n| n > MAX_GRID_NODES || n != self.levels.len()) {
            return Err(format!(
                "the imported ground must be a grid of 2 to {MAX_GRID_NODES} heights"
            ));
        }
        if !(spacing_range.0..=spacing_range.1).contains(&self.spacing_m) {
            return Err(format!(
                "the imported ground's spacing must be between {} m and {} m",
                spacing_range.0, spacing_range.1
            ));
        }
        let inside = |v: f64| (-max_coordinate_m..=max_coordinate_m).contains(&v);
        let span = self.spacing_m * (self.cols.max(self.rows) - 1) as f64;
        if !(inside(self.origin.0) && inside(self.origin.1) && inside(span)) {
            return Err(format!(
                "the imported ground must lie within {max_coordinate_m} m of the origin"
            ));
        }
        let finite = self.low_m.is_finite() && self.step_m.is_finite() && self.step_m >= 0.0;
        if !finite {
            return Err("the imported ground's heights are not usable".to_owned());
        }
        Ok(())
    }

    /// The height of node (`col`, `row`), clamped to the grid.
    #[must_use]
    pub fn node(&self, col: isize, row: isize) -> f64 {
        // Nodes past the edge repeat the edge.
        let c = col.clamp(0, self.cols as isize - 1) as usize;
        let r = row.clamp(0, self.rows as isize - 1) as usize;
        self.low_m + self.step_m * f64::from(self.levels[r * self.cols + c])
    }

    /// The lowest and highest height the grid can give, metres (the spline may pass its
    /// nodes by [`SPLINE_OVERSHOOT_SHARE`] of the range at a sharp step).
    #[must_use]
    pub fn height_range(&self) -> (f64, f64) {
        let span = self.step_m * f64::from(HEIGHT_LEVELS);
        let overshoot = span * SPLINE_OVERSHOOT_SHARE;
        (self.low_m - overshoot, self.low_m + span + overshoot)
    }

    /// The height at plan point `p`, metres.
    #[must_use]
    pub fn height_at(&self, p: PlanPoint) -> f64 {
        // Step 1: the cell and the fractions across it, clamped to the grid.
        let fx = ((p.0 - self.origin.0) / self.spacing_m).clamp(0.0, (self.cols - 1) as f64);
        let fy = ((p.1 - self.origin.1) / self.spacing_m).clamp(0.0, (self.rows - 1) as f64);
        let (c, r) = (
            fx.floor().min((self.cols - 2) as f64),
            fy.floor().min((self.rows - 2) as f64),
        );
        let (wx, wy) = (catmull_rom_weights(fx - c), catmull_rom_weights(fy - r));
        // Step 2: the 4 by 4 nodes round it, weighted.
        let (c, r) = (c as isize, r as isize);
        let mut sum = 0.0;
        for (j, wy) in wy.iter().enumerate() {
            let row: f64 = wx
                .iter()
                .enumerate()
                .map(|(i, wx)| wx * self.node(c - 1 + i as isize, r - 1 + j as isize))
                .sum();
            sum += wy * row;
        }
        sum
    }
}

#[cfg(test)]
mod tests;
