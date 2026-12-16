//! How a mesh's single UV set is laid out (T-165, MESH-5).
//!
//! AC's multilayer shaders sample the macro colour, the mask and the detail normal
//! map at the mesh UV, and the detail colours at world X and Z. So the UV only has
//! to place each vertex in the macro image: a ribbon asks a [`RibbonUv`] for each
//! vertex's UV, and ground meshes are laid out over a square [`PlanFrame`].

use crate::kn5::Mesh;
use crate::math::Vec3;
use crate::track::Frame;

/// One ribbon vertex, as a [`RibbonUv`] sees it.
pub struct UvPoint<'a> {
    /// The centreline frame the vertex row belongs to.
    pub frame: &'a Frame,
    /// Metres from the centreline, positive towards the frame's left.
    pub lateral: f64,
    /// The low end of the ribbon's lateral range at this frame.
    pub low: f64,
    /// Metres along the line from its first sample (past the length on a loop's
    /// closing row).
    pub along: f64,
    /// The vertex's world position.
    pub position: Vec3,
}

/// Lays out a ribbon's UVs. A layout may cut the ribbon into pieces, each with its
/// own stretch of the image: the ribbon then starts a new mesh where the piece
/// changes, so each mesh's UVs stay continuous.
pub trait RibbonUv {
    /// The piece metre `along` falls in; a layout with one piece returns 0.
    fn piece(&self, along: f64) -> usize;

    /// The UV of `point`, laid out as part of `piece` (a mesh's last row may lie
    /// just past its piece's end, and is still laid out with that piece).
    fn uv(&self, point: &UvPoint, piece: usize) -> [f32; 2];
}

/// The first exports' layout: the image repeats every `along_m` along the line and
/// every `across_m` across the ribbon, from its low edge. One piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TiledUv {
    /// Metres along the line per repeat (V).
    pub along_m: f64,
    /// Metres across the ribbon per repeat (U).
    pub across_m: f64,
}

/// A tiling for tests that do not look at UVs: 10 m along and across.
#[cfg(test)]
pub(crate) const TEST_TILED: TiledUv = TiledUv {
    along_m: 10.0,
    across_m: 10.0,
};

impl TiledUv {
    /// Whether both repeats are positive and finite.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        [self.along_m, self.across_m]
            .iter()
            .all(|t| t.is_finite() && *t > 0.0)
    }
}

impl RibbonUv for TiledUv {
    fn piece(&self, _along: f64) -> usize {
        0
    }

    fn uv(&self, point: &UvPoint, _piece: usize) -> [f32; 2] {
        [
            ((point.lateral - point.low) / self.across_m) as f32,
            (point.along / self.along_m) as f32,
        ]
    }
}

/// A square of the ground, `size_m` on a side from (`min_x`, `min_z`), that one
/// macro image covers: U runs with world X and V with world Z, 0 to 1 across it.
/// Ground beyond it repeats the image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanFrame {
    /// World X of the square's first edge, metres.
    pub min_x: f64,
    /// World Z of the square's first edge, metres.
    pub min_z: f64,
    /// Side of the square, metres.
    pub size_m: f64,
}

impl PlanFrame {
    /// The square of side `size_m` centred on the box round `points` (the road),
    /// or on the origin when there are none.
    #[must_use]
    pub fn centred_on(points: impl IntoIterator<Item = Vec3>, size_m: f64) -> Self {
        // The box's centre, then half the side either way.
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in points {
            lo = [lo[0].min(p.x), lo[1].min(p.z)];
            hi = [hi[0].max(p.x), hi[1].max(p.z)];
        }
        let centre = if lo[0] > hi[0] {
            [0.0; 2]
        } else {
            [f64::midpoint(lo[0], hi[0]), f64::midpoint(lo[1], hi[1])]
        };
        Self {
            min_x: centre[0] - size_m / 2.0,
            min_z: centre[1] - size_m / 2.0,
            size_m,
        }
    }

    /// The UV of world position `p`.
    #[must_use]
    pub fn uv_at(&self, p: [f32; 3]) -> [f32; 2] {
        [
            ((f64::from(p[0]) - self.min_x) / self.size_m) as f32,
            ((f64::from(p[2]) - self.min_z) / self.size_m) as f32,
        ]
    }

    /// Lays out every vertex of `mesh` over this square.
    pub fn apply(&self, mesh: &mut Mesh) {
        for v in &mut mesh.vertices {
            v.uv = self.uv_at(v.position);
        }
    }
}

impl RibbonUv for PlanFrame {
    fn piece(&self, _along: f64) -> usize {
        0
    }

    fn uv(&self, point: &UvPoint, _piece: usize) -> [f32; 2] {
        self.uv_at(point.position.to_f32())
    }
}

#[cfg(test)]
mod tests;
