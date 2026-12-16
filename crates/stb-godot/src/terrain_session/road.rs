//! The preview's road and kerb meshes (T-018, T-020), with UVs from the same
//! texture layout the export builds (T-165).

use stb_core::mesh::TiledUv;
use stb_core::scene::{AREA_TILE_M, TextureLayout};

use super::{MeshArrays, TerrainSession, kerb_arrays, road_arrays};

/// UVs for a road the texture atlas cannot hold (wider than the atlas): the first
/// exports' tiling, which only the export's own error would ever show.
pub(super) const FALLBACK_UV: TiledUv = TiledUv {
    along_m: AREA_TILE_M,
    across_m: AREA_TILE_M,
};

impl TerrainSession {
    /// The road surface's mesh arrays, for drawing (T-018), cut where kerbs are drawn.
    #[must_use]
    pub fn road_arrays(&self) -> MeshArrays {
        let layout = self.texture_layout();
        match &layout {
            Some(l) => road_arrays(&self.frames, self.closed, &l.lap_run()),
            None => road_arrays(&self.frames, self.closed, &FALLBACK_UV),
        }
    }

    /// The macro layout the export would use for this road and pit lane (T-165);
    /// `None` before a road is set or for a road wider than the atlas.
    #[must_use]
    pub fn texture_layout(&self) -> Option<TextureLayout> {
        let lap_m = self.frames.last().map(|f| f.distance)?;
        let pit = self.pit.as_ref().map_or(&[][..], |p| p.lane.frames());
        TextureLayout::new(&self.frames, lap_m, pit)
    }

    /// The kerbs' mesh arrays, for drawing with the kerb material (T-020).
    #[must_use]
    pub fn kerb_arrays(&self) -> Vec<MeshArrays> {
        kerb_arrays(&self.frames, &self.kerbs)
    }
}

#[cfg(test)]
mod tests;
