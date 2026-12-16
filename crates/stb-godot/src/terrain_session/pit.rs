//! The pit lane in the 3D preview (T-132): the export's `PIT` road, drawn on the same
//! strips as the main road so what you see is what the export writes.

use stb_core::kn5::MAX_MESH_VERTICES;
use stb_core::pit::Paint;
use stb_core::scene::{PitScene, paint_meshes};

use super::road::FALLBACK_UV;
use super::{MeshArrays, TerrainSession, road_arrays};

/// How far the preview draws the pit lane above its exported height, metres, so it
/// never z-fights the ground tiles it lies on (the export's own lift is 2 cm).
pub const PIT_PREVIEW_RAISE_M: f64 = 0.03;

impl TerrainSession {
    /// Sets the pit lane drawn beside the road, or `None` for no lane. It changes no
    /// ground, so no tiles need redrawing; redraw the pit lane.
    pub fn set_pit(&mut self, pit: Option<PitScene>) {
        self.pit = pit;
    }

    /// The pit lane's mesh arrays, for drawing with the road material, laid out after
    /// the lap in the road's atlas; `None` with no lane (or no layout). The lane is an
    /// open road: its ends are not joined.
    #[must_use]
    pub fn pit_arrays(&self) -> Option<MeshArrays> {
        let pit = self.pit.as_ref()?;
        // The lane's run in the road's atlas, or plain tiling before a road is set.
        let frames = pit.lane.frames();
        let mut arrays = match self.texture_layout() {
            Some(layout) => road_arrays(frames, false, &layout.pit_run()),
            None => road_arrays(frames, false, &FALLBACK_UV),
        };
        // Lift every vertex a little so the lane wins over the ground in the depth test.
        for p in &mut arrays.positions {
            p[1] += PIT_PREVIEW_RAISE_M as f32;
        }
        Some(arrays)
    }
}

/// One colour of pit paint's mesh arrays, to draw with that colour's material.
#[derive(Debug, Clone, PartialEq)]
pub struct PaintArrays {
    /// The paint's colour, which picks its material.
    pub paint: Paint,
    /// The mesh to draw.
    pub arrays: MeshArrays,
}

impl TerrainSession {
    /// The pit lane's paint meshes (T-136), one per mesh and colour, lifted with the lane.
    /// Empty with no lane or no markings.
    #[must_use]
    pub fn pit_paint_arrays(&self) -> Vec<PaintArrays> {
        let Some(pit) = self.pit.as_ref() else {
            return Vec::new();
        };
        paint_meshes(&pit.paint, MAX_MESH_VERTICES)
            .iter()
            .map(|(paint, mesh)| {
                let mut arrays = MeshArrays::from_mesh(mesh);
                for p in &mut arrays.positions {
                    p[1] += PIT_PREVIEW_RAISE_M as f32;
                }
                PaintArrays {
                    paint: *paint,
                    arrays,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
