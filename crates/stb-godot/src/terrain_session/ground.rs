//! Where the preview's ground is, for the Land terrain tool in the 3D preview: the
//! ground point under a mouse ray (to add or pick a terrain point there) and the
//! ground's height at a map position (to stand a point's marker on).

use stb_core::handle::Ray;
use stb_core::math::Vec3;
use stb_core::terrain::raycast;

use super::{MAX_RAY_M, TerrainSession};

impl TerrainSession {
    /// The shown ground's point under `ray`, or `None` when it misses (or there is no
    /// ground yet). Unlike [`TerrainSession::place`] it moves nothing.
    #[must_use]
    pub fn ground_hit(&self, ray: &Ray) -> Option<Vec3> {
        raycast(self.shown.as_ref()?, ray, MAX_RAY_M)
    }

    /// The shown ground's height at world (`x`, `z`), or `None` off the ground.
    #[must_use]
    pub fn ground_height(&self, x: f64, z: f64) -> Option<f64> {
        // Off the grid there is no ground to stand on.
        let hf = self.shown.as_ref()?;
        let (col, row) = hf.spec().to_grid(x, z);
        let inside = |v: f64, n: usize| (0.0..=(n - 1) as f64).contains(&v);
        (inside(col, hf.spec().cols) && inside(row, hf.spec().rows)).then(|| hf.sample(x, z))
    }
}

#[cfg(test)]
mod tests;
