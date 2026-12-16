//! Reading heights between an elevation file's values, and filling the places the file
//! has none.

use std::collections::VecDeque;

use crate::ground::catmull_rom_weights;

/// Heights read from a file: `cols` by `rows` values, row by row, NaN where missing.
#[derive(Debug, Clone, Copy)]
pub struct Values<'a> {
    /// The heights.
    pub heights: &'a [f32],
    /// Values per row.
    pub cols: usize,
    /// Rows.
    pub rows: usize,
}

impl Values<'_> {
    /// The value at (`col`, `row`) clamped to the grid.
    #[must_use]
    pub fn at(&self, col: isize, row: isize) -> f32 {
        let c = col.clamp(0, self.cols as isize - 1) as usize;
        let r = row.clamp(0, self.rows as isize - 1) as usize;
        self.heights[r * self.cols + c]
    }

    /// The height at fractional value index (`fc`, `fr`): a Catmull-Rom spline when all
    /// sixteen values round it are there, otherwise the nearest of the four that is;
    /// NaN past the grid by more than half a value or with none of the four.
    #[must_use]
    pub fn sample(&self, fc: f64, fr: f64) -> f32 {
        // Step 1: outside the values (a half-value border counts as inside).
        let (last_c, last_r) = ((self.cols - 1) as f64, (self.rows - 1) as f64);
        if !(-0.5..=last_c + 0.5).contains(&fc) || !(-0.5..=last_r + 0.5).contains(&fr) {
            return f32::NAN;
        }
        let (fc, fr) = (fc.clamp(0.0, last_c), fr.clamp(0.0, last_r));
        let (c, r) = (fc.floor() as isize, fr.floor() as isize);
        let (tc, tr) = (fc - c as f64, fr - r as f64);
        // Step 2: the spline over the 4 by 4 values.
        let (wc, wr) = (catmull_rom_weights(tc), catmull_rom_weights(tr));
        let mut sum = 0.0_f64;
        for (j, wr) in wr.iter().enumerate() {
            for (i, wc) in wc.iter().enumerate() {
                sum += wr * wc * f64::from(self.at(c - 1 + i as isize, r - 1 + j as isize));
            }
        }
        if sum.is_finite() {
            return sum as f32;
        }
        // Step 3: a gap nearby, so the nearest value there is.
        let mut corners = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| {
            let d = (tc - f64::from(i)).hypot(tr - f64::from(j));
            (d, self.at(c + i as isize, r + j as isize))
        });
        corners.sort_by(|a, b| a.0.total_cmp(&b.0));
        corners
            .iter()
            .map(|c| c.1)
            .find(|h| h.is_finite())
            .unwrap_or(f32::NAN)
    }
}

/// Fills every NaN in the `cols`-wide grid `heights` with the height of the nearest
/// filled node (counted in steps along rows and columns), so the ground carries on flat
/// past the file's edge or across a hole. Returns how many were filled.
pub fn fill_gaps(heights: &mut [f32], cols: usize) -> usize {
    // A breadth-first spread from every filled node at once.
    let mut queue: VecDeque<usize> = (0..heights.len())
        .filter(|&i| heights[i].is_finite())
        .collect();
    let mut filled = 0;
    while let Some(i) = queue.pop_front() {
        let (c, r) = (i % cols, i / cols);
        let next = [
            (c > 0).then(|| i - 1),
            (c + 1 < cols).then(|| i + 1),
            (r > 0).then(|| i - cols),
            (i + cols < heights.len()).then(|| i + cols),
        ];
        for n in next.into_iter().flatten() {
            if heights[n].is_nan() {
                heights[n] = heights[i];
                filled += 1;
                queue.push_back(n);
            }
        }
    }
    filled
}

#[cfg(test)]
mod tests;
