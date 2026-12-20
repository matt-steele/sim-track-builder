//! One map on the terrain grid.

use crate::terrain::GridSpec;

/// One `f32` per terrain node on a [`GridSpec`], row by row (`index = row * cols + col`).
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// Where the grid sits.
    spec: GridSpec,
    /// One value per node.
    values: Vec<f32>,
}

impl Field {
    /// A field of `values` on `spec`.
    ///
    /// # Panics
    /// If `values` is not one per node: a field built from the wrong grid is a bug.
    #[must_use]
    pub fn new(spec: GridSpec, values: Vec<f32>) -> Self {
        // The grid and the values must agree before anything indexes them.
        assert_eq!(
            values.len(),
            spec.cols * spec.rows,
            "a field needs one value per grid node"
        );
        Self { spec, values }
    }

    /// The grid the values sit on.
    #[must_use]
    pub fn spec(&self) -> &GridSpec {
        &self.spec
    }

    /// Every value, row by row.
    #[must_use]
    pub fn values(&self) -> &[f32] {
        &self.values
    }

    /// The value at a node; columns and rows past the edge are clamped to it.
    #[must_use]
    pub fn get(&self, col: usize, row: usize) -> f32 {
        let col = col.min(self.spec.cols - 1);
        let row = row.min(self.spec.rows - 1);
        self.values[row * self.spec.cols + col]
    }

    /// Lowest and highest values (finite ones only), or `None` for an empty field.
    #[must_use]
    pub fn range(&self) -> Option<(f32, f32)> {
        // Fold the finite values; nothing finite means no range.
        let mut finite = self.values.iter().copied().filter(|v| v.is_finite());
        let first = finite.next()?;
        Some(finite.fold((first, first), |(lo, hi), v| (lo.min(v), hi.max(v))))
    }

    /// The value at a node as a share of `lo..hi`, clamped to 0..1 (0 when `hi <= lo`).
    #[must_use]
    pub fn share(&self, col: usize, row: usize, lo: f32, hi: f32) -> f32 {
        if hi <= lo {
            return 0.0;
        }
        ((self.get(col, row) - lo) / (hi - lo)).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests;
