//! The road's wear for the 3D preview (T-175): the macro image the export paints,
//! from the same lap, AI line and pit lane, so the preview shows the band where the
//! export puts it.

use super::state::Editor;
use crate::acdata::AiParams;
use crate::line::ai_centreline_on;
use crate::scene::{TextureLayout, starting_at};
use crate::surface::{RoadSurface, lift};
use crate::texture::Image;
use crate::track::Centreline;
use crate::wear::{macro_side, road_wear};

impl Editor {
    /// The road's macro image with its wear, as an export of `side` pixels paints it
    /// (with the default AI settings, which the app's export uses). `None` for an
    /// open section or a lap that does not export (the export says why).
    #[must_use]
    pub fn road_macro_image(&self, side: u32) -> Option<Image> {
        // Step 1: the road and the AI line the export drives on it.
        let surface = self.road_surface().ok()?;
        let (road, ai_line) = self.wear_lines(&surface)?;
        // Step 2: the pit lane for the atlas's layout.
        let pit = self.pit_scene();
        let pit_frames = pit.as_ref().map_or(&[][..], |p| p.lane.frames());
        let layout = TextureLayout::new(road.frames(), road.length(), pit_frames)?;
        // Step 3: the wear, painted as the export paints it.
        road_wear(
            &road,
            &ai_line,
            &AiParams::default(),
            &layout,
            macro_side(side),
        )
        .ok()
    }

    /// The road the export builds, raised onto `surface`, and its AI line: the lap
    /// restarted at its start line, or a point-to-point road from end to end (T-071).
    /// `None` for an open section or a lap that does not export.
    fn wear_lines(&self, surface: &dyn RoadSurface) -> Option<(Centreline, Centreline)> {
        if self.document().is_point_to_point() {
            let road = lift(&self.layout().open_centreline().ok()?, surface).ok()?;
            let ai_line = self.export_ai_line(&road, surface).ok()?;
            return Some((road, ai_line));
        }
        // The lap restarted where the export starts it, and the AI line from there.
        let lap = self.export_lap()?;
        let raised = lift(&self.layout().centreline().ok()?, surface).ok()?;
        let road = starting_at(&raised, lap.start_m).ok()?;
        let start = road.frames()[0].position;
        let ai_line = ai_centreline_on(self.layout(), self.racing_line(), start, surface).ok()?;
        Some((road, ai_line))
    }
}

#[cfg(test)]
mod tests;
