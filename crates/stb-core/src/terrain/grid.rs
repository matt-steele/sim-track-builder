//! The terrain's height grid: nodes on a square lattice in the X/Z ground plane,
//! each holding a height (Y) in metres.

use super::{MAX_NODES_PER_SIDE, MIN_NODES_PER_SIDE, TerrainError};
use crate::math::Vec3;

/// Where the grid sits and how fine it is. Node `(col, row)` is at
/// `x = origin_x + col * spacing_m`, `z = origin_z + row * spacing_m`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridSpec {
    /// X of node (0, 0), metres.
    pub origin_x: f64,
    /// Z of node (0, 0), metres.
    pub origin_z: f64,
    /// Distance between neighbouring nodes, metres.
    pub spacing_m: f64,
    /// Nodes along X.
    pub cols: usize,
    /// Nodes along Z.
    pub rows: usize,
}

impl GridSpec {
    /// The smallest grid at `spacing_m` that covers the box `min`..`max`
    /// (X, Z) with `margin_m` to spare on every side.
    ///
    /// # Errors
    /// [`TerrainError`] when the inputs are not finite, the spacing is not
    /// positive, or the grid would be too large.
    pub fn around(
        min: [f64; 2],
        max: [f64; 2],
        margin_m: f64,
        spacing_m: f64,
    ) -> Result<Self, TerrainError> {
        // Grow the box by the margin, then count the cells needed to cover it.
        if !(spacing_m.is_finite() && spacing_m > 0.0) {
            return Err(TerrainError::BadSpacing);
        }
        let corners = [min[0], min[1], max[0], max[1], margin_m];
        if !corners.iter().all(|v| v.is_finite()) {
            return Err(TerrainError::BadOrigin);
        }
        let nodes =
            |lo: f64, hi: f64| ((hi - lo + 2.0 * margin_m) / spacing_m).ceil().max(1.0) + 1.0;
        let spec = Self {
            origin_x: min[0] - margin_m,
            origin_z: min[1] - margin_m,
            spacing_m,
            cols: nodes(min[0], max[0]).min(usize::MAX as f64) as usize,
            rows: nodes(min[1], max[1]).min(usize::MAX as f64) as usize,
        };
        spec.validate()?;
        Ok(spec)
    }

    /// Checks the spec describes a usable grid.
    ///
    /// # Errors
    /// [`TerrainError`] for a bad spacing, origin or size.
    pub fn validate(&self) -> Result<(), TerrainError> {
        if !(self.spacing_m.is_finite() && self.spacing_m > 0.0) {
            return Err(TerrainError::BadSpacing);
        }
        if !(self.origin_x.is_finite() && self.origin_z.is_finite()) {
            return Err(TerrainError::BadOrigin);
        }
        let ok = |n: usize| (MIN_NODES_PER_SIDE..=MAX_NODES_PER_SIDE).contains(&n);
        if !(ok(self.cols) && ok(self.rows)) {
            return Err(TerrainError::BadSize);
        }
        Ok(())
    }

    /// The grid position (fractional column, row) of world point `x`, `z`.
    #[must_use]
    pub fn to_grid(&self, x: f64, z: f64) -> (f64, f64) {
        (
            (x - self.origin_x) / self.spacing_m,
            (z - self.origin_z) / self.spacing_m,
        )
    }
}

/// Heights on a [`GridSpec`], stored row by row (`index = row * cols + col`).
#[derive(Debug, Clone, PartialEq)]
pub struct Heightfield {
    /// Where the grid sits.
    spec: GridSpec,
    /// One height per node, metres.
    heights: Vec<f32>,
}

impl Heightfield {
    /// A level grid at `height_m`.
    ///
    /// # Errors
    /// [`TerrainError`] for a bad spec or a height that is not finite.
    pub fn flat(spec: GridSpec, height_m: f64) -> Result<Self, TerrainError> {
        spec.validate()?;
        if !height_m.is_finite() {
            return Err(TerrainError::BadValue);
        }
        Ok(Self {
            spec,
            heights: vec![height_m as f32; spec.cols * spec.rows],
        })
    }

    /// Where the grid sits.
    #[must_use]
    pub fn spec(&self) -> &GridSpec {
        &self.spec
    }

    /// All heights, row by row.
    #[must_use]
    pub fn heights(&self) -> &[f32] {
        &self.heights
    }

    /// The height at a node; columns and rows past the edge are clamped to it.
    #[must_use]
    pub fn height(&self, col: usize, row: usize) -> f64 {
        let col = col.min(self.spec.cols - 1);
        let row = row.min(self.spec.rows - 1);
        f64::from(self.heights[row * self.spec.cols + col])
    }

    /// Sets the height at a node. Nodes outside the grid, and heights that are
    /// not finite, are ignored (brushes reach past the edge freely).
    pub fn set_height(&mut self, col: usize, row: usize, height_m: f64) {
        if col < self.spec.cols && row < self.spec.rows && height_m.is_finite() {
            self.heights[row * self.spec.cols + col] = height_m as f32;
        }
    }

    /// The world position of a node, including its height.
    #[must_use]
    pub fn node_position(&self, col: usize, row: usize) -> Vec3 {
        Vec3::new(
            self.spec.origin_x + col as f64 * self.spec.spacing_m,
            self.height(col, row),
            self.spec.origin_z + row as f64 * self.spec.spacing_m,
        )
    }

    /// The node nearest world point `x`, `z`, clamped to the grid.
    #[must_use]
    pub fn nearest_node(&self, x: f64, z: f64) -> (usize, usize) {
        let (gc, gr) = self.spec.to_grid(x, z);
        let clamp = |v: f64, n: usize| v.round().clamp(0.0, (n - 1) as f64) as usize;
        (clamp(gc, self.spec.cols), clamp(gr, self.spec.rows))
    }

    /// The height at any world point, interpolated between the four nodes
    /// around it; points off the grid take the nearest edge's height.
    #[must_use]
    pub fn sample(&self, x: f64, z: f64) -> f64 {
        // Clamp into the grid, split into cell and fraction, then blend.
        let (gc, gr) = self.spec.to_grid(x, z);
        let gc = gc.clamp(0.0, (self.spec.cols - 1) as f64);
        let gr = gr.clamp(0.0, (self.spec.rows - 1) as f64);
        let (c, r) = (gc.floor() as usize, gr.floor() as usize);
        let (fc, fr) = (gc - c as f64, gr - r as f64);
        let top = lerp(self.height(c, r), self.height(c + 1, r), fc);
        let bottom = lerp(self.height(c, r + 1), self.height(c + 1, r + 1), fc);
        lerp(top, bottom, fr)
    }

    /// The unit surface normal at a node, from the slopes to its neighbours.
    #[must_use]
    pub fn normal(&self, col: usize, row: usize) -> Vec3 {
        // Central differences, one-sided at the edges.
        let (dx, dz) = self.slope(col, row);
        Vec3::new(-dx, 1.0, -dz).normalized()
    }

    /// The unit tangent at a node: the surface direction along +X.
    #[must_use]
    pub fn tangent(&self, col: usize, row: usize) -> Vec3 {
        let (dx, _) = self.slope(col, row);
        Vec3::new(1.0, dx, 0.0).normalized()
    }

    /// Height change per metre along X and along Z at a node.
    fn slope(&self, col: usize, row: usize) -> (f64, f64) {
        let s = self.spec.spacing_m;
        let diff = |lo: usize, hi: usize, h: &dyn Fn(usize) -> f64| {
            (h(hi) - h(lo)) / ((hi - lo) as f64 * s)
        };
        let (cl, ch) = (col.saturating_sub(1), (col + 1).min(self.spec.cols - 1));
        let (rl, rh) = (row.saturating_sub(1), (row + 1).min(self.spec.rows - 1));
        let dx = diff(cl, ch, &|c| self.height(c, row));
        let dz = diff(rl, rh, &|r| self.height(col, r));
        (dx, dz)
    }

    /// Lowest and highest heights on the grid, metres.
    #[must_use]
    pub fn height_range(&self) -> (f64, f64) {
        let lo = self.heights.iter().copied().fold(f32::MAX, f32::min);
        let hi = self.heights.iter().copied().fold(f32::MIN, f32::max);
        (f64::from(lo), f64::from(hi))
    }
}

/// Linear interpolation from `a` at 0 to `b` at 1.
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests;
