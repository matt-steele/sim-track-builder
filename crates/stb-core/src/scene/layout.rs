//! Where each surface's macro image lies on the track (T-165): the road and pit
//! lane folded into a [`RoadAtlas`], the grass (land, grass areas and bands) under
//! one [`PlanFrame`]. The export and the 3D preview both build this from the road,
//! so their UVs agree.
//!
//! Both images cover a fixed number of metres, so the multilayer materials'
//! `detailNMMult` (detail normal repeats per UV unit) is a constant and the preview
//! can share one material per surface between tracks.

use crate::mesh::{AtlasRun, PlanFrame, RoadAtlas};
use crate::track::Frame;

/// Metres the road's macro image covers on each side. 1,024 m holds about 40 km
/// of a 20 m road; a longer road reuses the first columns' pixels.
pub const ROAD_ATLAS_M: f64 = 1024.0;
/// Metres the grass's macro image covers on each side, centred on the road; ground
/// beyond it repeats the image.
pub const LAND_FRAME_M: f64 = 4096.0;
/// Metres per repeat of the road's detail normal map.
pub const ROAD_NORMAL_TILE_M: f64 = 4.0;
/// Metres per repeat of the grass's detail normal map.
pub const GRASS_NORMAL_TILE_M: f64 = 4.0;

/// The road's `detailNMMult`: detail normal repeats per UV unit of the atlas.
#[must_use]
pub fn road_normal_mult() -> f64 {
    ROAD_ATLAS_M / ROAD_NORMAL_TILE_M
}

/// The grass's `detailNMMult`: detail normal repeats per UV unit of its frame.
#[must_use]
pub fn grass_normal_mult() -> f64 {
    LAND_FRAME_M / GRASS_NORMAL_TILE_M
}

/// The grass's square for a lap through `lap` frames: [`LAND_FRAME_M`] a side,
/// centred on the road.
#[must_use]
pub fn land_plan(lap: &[Frame]) -> PlanFrame {
    PlanFrame::centred_on(lap.iter().map(|f| f.position), LAND_FRAME_M)
}

/// The macro layouts of one track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureLayout {
    /// The road's atlas.
    pub atlas: RoadAtlas,
    /// Where the pit lane starts in the atlas's running length, metres (after the lap).
    pub pit_offset_m: f64,
    /// The pit lane's length, metres; 0 with no pit lane.
    pub pit_m: f64,
    /// The grass's square.
    pub plan: PlanFrame,
}

impl TextureLayout {
    /// The layout for a lap of `lap_m` metres through `lap` frames, and the pit
    /// lane's frames (empty for none). `None` when the road is wider than the atlas.
    #[must_use]
    pub fn new(lap: &[Frame], lap_m: f64, pit: &[Frame]) -> Option<Self> {
        // The widest frame of either road sets the column width.
        let widest = lap.iter().chain(pit).map(Frame::width).fold(0.0, f64::max);
        let atlas = RoadAtlas::new(ROAD_ATLAS_M, widest, ROAD_NORMAL_TILE_M)?;
        Some(Self {
            atlas,
            pit_offset_m: atlas.next_offset(lap_m),
            pit_m: pit.last().map_or(0.0, |frame| frame.distance),
            plan: land_plan(lap),
        })
    }

    /// The lap's run in the atlas.
    #[must_use]
    pub fn lap_run(&self) -> AtlasRun<'_> {
        AtlasRun {
            atlas: &self.atlas,
            offset_m: 0.0,
        }
    }

    /// The pit lane's run in the atlas.
    #[must_use]
    pub fn pit_run(&self) -> AtlasRun<'_> {
        AtlasRun {
            atlas: &self.atlas,
            offset_m: self.pit_offset_m,
        }
    }
}

#[cfg(test)]
mod tests;
