//! Walls in an export (T-022): each wall's cross-sections on the current layout, at
//! the road edge's height, for the scene to stand on the ground it builds.

use super::state::Editor;
use crate::export::{ExportError, ExportSpec};
use crate::scene::WallBuild;
use crate::surface::RoadSurface;
use crate::wall::{wall_sections, wall_span};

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
        let (doc, layout) = (self.document(), self.layout());
        for wall in doc.walls() {
            let span = wall_span(wall, doc.ids(), layout)
                .map_err(|e| ExportError::Wall(wall.id.clone(), e))?;
            // The wall's road edge: its side of the road at full half width.
            let edge_height = |s: f64| {
                let half = layout.track_at(s).half_width;
                surface.height(s, wall.side.sign() * half, half, half)
            };
            spec.scene.walls.push(WallBuild {
                kind: wall.kind,
                height_m: wall.height_m,
                sections: wall_sections(wall, span, layout, &edge_height),
            });
        }
        Ok(spec)
    }
}

#[cfg(test)]
mod tests;
