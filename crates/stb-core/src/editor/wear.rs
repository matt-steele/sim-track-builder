//! The road's wear for the 3D preview (T-175): the macro image the export paints,
//! from the same lap, AI line and pit lane, so the preview shows the band where the
//! export puts it.

use super::state::Editor;
use crate::acdata::AiParams;
use crate::line::ai_centreline_on;
use crate::mesh::PlanFrame;
use crate::scene::{TextureLayout, land_plan, starting_at};
use crate::site_photo::{class_mask, macro_side as land_macro_side, mask_side};
use crate::surface::{RoadSurface, lift};
use crate::texture::Image;
use crate::track::Centreline;
use crate::wear::{macro_side, road_wear};

/// The land's colour map for the 3D preview (T-218) and the ground it covers.
#[derive(Debug, Clone, PartialEq)]
pub struct LandMacro {
    /// The photo laid over the frame.
    pub image: Image,
    /// What the ground is at each place on it, as the export's mask says (T-241): the
    /// weight of lawn, dry dirt, scrub and gravel in red, green, blue and alpha.
    pub mask: Image,
    /// The square of ground the image covers, as the export's land UVs use.
    pub frame: PlanFrame,
}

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
        let road = self.export_road(surface)?;
        if self.document().is_point_to_point() {
            let ai_line = self.export_ai_line(&road, surface).ok()?;
            return Some((road, ai_line));
        }
        // The AI line from where the export starts the lap.
        let start = road.frames()[0].position;
        let ai_line = ai_centreline_on(self.layout(), self.racing_line(), start, surface).ok()?;
        Some((road, ai_line))
    }

    /// The road the export builds, raised onto `surface`: the lap restarted at its
    /// start line, or a point-to-point road from end to end. `None` for an open
    /// section or a lap that does not export.
    fn export_road(&self, surface: &dyn RoadSurface) -> Option<Centreline> {
        if self.document().is_point_to_point() {
            return lift(&self.layout().open_centreline().ok()?, surface).ok();
        }
        // The lap restarted where the export starts it.
        let lap = self.export_lap()?;
        let raised = lift(&self.layout().centreline().ok()?, surface).ok()?;
        starting_at(&raised, lap.start_m).ok()
    }

    /// The land's colour map from the site photo as an export of `side` pixels makes
    /// it, with the square of ground it covers (T-218), for the 3D preview. `None`
    /// unless the track's ground is the site photo and its photo can be read, or for
    /// a road that does not export.
    #[must_use]
    pub fn land_macro_image(&self, side: u32) -> Option<LandMacro> {
        // Step 1: only the site photo ground has a photo macro.
        let photo = self
            .document()
            .ground_material()
            .needs_photo()
            .then(|| self.document().site_photo())??;
        // Step 2: the square the land's UVs lie in, round the lap as the export sees it.
        let surface = self.road_surface().ok()?;
        let road = self.export_road(&surface)?;
        let frame = land_plan(road.frames());
        // Step 3: the photo laid on it, at the size the export makes it.
        let image = photo.macro_image(&frame, land_macro_side(side), road.frames());
        let mask = class_mask(&image, mask_side(image.width()));
        Some(LandMacro { image, mask, frame })
    }
}

#[cfg(test)]
mod tests;
