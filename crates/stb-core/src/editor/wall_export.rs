//! Walls in an export (T-022): each wall's cross-sections on the current layout, at
//! the road edge's height, for the scene to stand on the ground it builds.

use super::state::Editor;
use crate::export::{ExportError, ExportSpec};
use crate::scene::WallBuild;
use crate::surface::{CurveError, RoadSurface};
use crate::wall::{FreeWall, Wall, WallError, wall_fit, wall_sections};

impl Editor {
    /// `spec` with the document's walls, measured on the layout with road heights
    /// from `surface`.
    ///
    /// # Errors
    /// [`ExportError::Wall`] naming the first wall that does not fit the layout.
    pub(super) fn with_walls(
        &self,
        mut spec: ExportSpec,
        surface: &dyn RoadSurface,
    ) -> Result<ExportSpec, ExportError> {
        for wall in self.document().walls() {
            let build = self
                .wall_build(wall, surface)
                .map_err(|e| ExportError::Wall(wall.id.clone(), e))?;
            spec.scene.walls.push(build);
        }
        // Walls drawn by map points follow the road ones (T-278); they cannot fail to fit.
        spec.scene
            .walls
            .extend(self.document().free_walls().iter().map(free_wall_build));
        Ok(spec)
    }

    /// The walls that fit the current layout, as the export measures them (at the
    /// road edge's height, for the caller to stand on its ground); the 3D preview
    /// draws these. A wall that no longer fits is left out, as the map shows it
    /// "does not fit".
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub fn wall_builds(&self) -> Result<Vec<WallBuild>, CurveError> {
        let surface = self.road_surface()?;
        Ok(self
            .document()
            .walls()
            .iter()
            .filter_map(|wall| self.wall_build(wall, &surface).ok())
            .chain(self.document().free_walls().iter().map(free_wall_build))
            .collect())
    }

    /// One wall's cross-sections on the layout, with road heights from `surface`.
    fn wall_build(&self, wall: &Wall, surface: &dyn RoadSurface) -> Result<WallBuild, WallError> {
        let (doc, layout) = (self.document(), self.layout());
        // Kerbs lie outside the road edge; a wall stands past them (T-176).
        let kerbs = self.fitting_kerb_bands();
        let fit = wall_fit(wall, doc.ids(), layout)?;
        // The wall's road edge: its side of the road, where the edge actually is (a
        // trimmed edge, T-279, not the full half width).
        let edge_height = |s: f64| {
            let sample = layout.track_at(s);
            let half = sample.half_width;
            surface.height(s, wall.side.sign() * sample.edge_m(wall.side), half, half)
        };
        Ok(WallBuild {
            kind: wall.kind,
            height_m: wall.height_m,
            sections: wall_sections(wall, &fit, layout, &edge_height, &|s| {
                kerbs.width_at(wall.side, s)
            }),
            layers: wall.layers,
            ad: wall.ad,
            hidden: false,
        })
    }
}

/// A wall drawn by map points, ready to stand on the ground the scene builds.
fn free_wall_build(wall: &FreeWall) -> WallBuild {
    WallBuild {
        kind: wall.kind,
        height_m: wall.height_m,
        sections: wall.sections(),
        layers: 0,
        ad: false,
        hidden: false,
    }
}

#[cfg(test)]
mod tests;
