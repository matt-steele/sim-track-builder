//! The preview's road and kerb meshes (T-018, T-020), with UVs from the same
//! texture layout the export builds (T-165).

use stb_core::editor::LapSpan;
use stb_core::mesh::TiledUv;
use stb_core::scene::{AREA_TILE_M, TextureLayout};
use stb_core::texture::{Image, kerb_atlas};
use stb_core::track::Frame;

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
        // A circuit is measured from the export's lap start (T-175), so the atlas matches.
        let frames = match self.lap {
            Some(lap) if self.closed => lap_frames(&self.frames, lap),
            _ => self.frames.clone(),
        };
        match &self.texture_layout() {
            Some(l) => road_arrays(&frames, self.closed, &l.lap_run()),
            None => road_arrays(&frames, self.closed, &FALLBACK_UV),
        }
    }

    /// Sets where the exported lap starts and how long it is (T-175; see
    /// `Editor::export_lap`), `None` when the road does not export as a lap. Redraw
    /// the road and pit lane after it.
    pub fn set_lap(&mut self, lap: Option<LapSpan>) {
        self.lap = lap;
    }

    /// The macro layout the export would use for this road and pit lane (T-165);
    /// `None` before a road is set or for a road wider than the atlas.
    #[must_use]
    pub fn texture_layout(&self) -> Option<TextureLayout> {
        // The export's lap length when known; otherwise up to the last frame.
        let last = self.frames.last().map(|f| f.distance)?;
        let lap_m = self.lap.map_or(last, |l| l.length_m);
        let pit = self.pit.as_ref().map_or(&[][..], |p| p.lane.frames());
        TextureLayout::new(&self.frames, lap_m, pit)
    }

    /// The kerbs' mesh arrays, for drawing with the kerb material (T-020).
    #[must_use]
    pub fn kerb_arrays(&self) -> Vec<MeshArrays> {
        kerb_arrays(&self.frames, &self.kerbs)
    }

    /// The kerb texture for the kerbs' colour patterns (T-234), `side` pixels square;
    /// none without kerbs. The same image the export writes as `kerb.dds`.
    #[must_use]
    pub fn kerb_texture(&self, side: i64) -> Option<Image> {
        // A side that is not a positive size becomes the smallest image.
        let side = u32::try_from(side).unwrap_or(1).max(1);
        (!self.kerbs.is_empty()).then(|| kerb_atlas(side, &self.kerbs.schemes()))
    }
}

/// A circuit's `frames` (measured from the layout's start) restarted at `lap`'s
/// start, as the export restarts its lap: the frames from there on come first, and
/// distances count from the start round the lap.
#[must_use]
pub fn lap_frames(frames: &[Frame], lap: LapSpan) -> Vec<Frame> {
    // The first frame at or past the start leads; the ones before it follow, a lap on.
    let first = frames.partition_point(|f| f.distance < lap.start_m);
    frames[first..]
        .iter()
        .chain(&frames[..first])
        .map(|f| {
            let mut f = *f;
            f.distance = (f.distance - lap.start_m).rem_euclid(lap.length_m);
            f
        })
        .collect()
}

#[cfg(test)]
mod tests;
