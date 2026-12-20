//! The terrain fields of a document's natural ground (vegetation design note, phase 1).

use super::document::Document;
use super::state::Editor;
use crate::ground::Landform;
use crate::layout::Layout;
use crate::terrain::{GridSpec, Heightfield, TerrainError};
use crate::terrain_fields::{
    Fields, OverlayKind, OverlayMesh, SolarSpec, compute_fields, overlay_mesh,
};

/// Metres of ground the fields cover past the road's bounding box, as far as the land
/// the export builds.
pub const FIELD_MARGIN_M: f64 = 100.0;
/// Metres between grid nodes, the land's own grid spacing.
pub const FIELD_SPACING_M: f64 = 4.0;
/// Metres past the road's edge the overlay stays clear of: the preview fits the ground
/// into the road there, so the natural ground the fields describe is not what is drawn.
pub const OVERLAY_ROAD_CLEARANCE_M: f64 = 30.0;

impl Document {
    /// The natural ground (terrain points, curves, relief and imported ground, before the
    /// road is fitted into it) on a grid round `layout`'s road, `spacing_m` between nodes
    /// and [`FIELD_MARGIN_M`] past the road.
    ///
    /// # Errors
    /// [`TerrainError`] when the grid would be too large or the layout has no samples.
    pub fn natural_ground(
        &self,
        layout: &Layout,
        spacing_m: f64,
    ) -> Result<Heightfield, TerrainError> {
        // Plan north is world -Z, so plan y flips sign for the grid's box.
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for sample in &layout.samples {
            let (x, z) = (sample.pose.x, -sample.pose.y);
            (lo, hi) = ([lo[0].min(x), lo[1].min(z)], [hi[0].max(x), hi[1].max(z)]);
        }
        let spec = GridSpec::around(lo, hi, FIELD_MARGIN_M, spacing_m)?;
        // Every node takes the land's height there.
        let land = Landform::with_curves(self.terrain_points(), self.terrain_curves())
            .with_relief(self.relief())
            .with_imported(self.imported_ground());
        let mut ground = Heightfield::flat(spec, 0.0)?;
        for row in 0..spec.rows {
            for col in 0..spec.cols {
                let at = ground.node_position(col, row);
                ground.set_height(col, row, land.height_at((at.x, -at.z)));
            }
        }
        Ok(ground)
    }
}

impl Editor {
    /// Every terrain field of the document's natural ground on a [`FIELD_SPACING_M`] grid,
    /// with the sun described by `sun`.
    ///
    /// # Errors
    /// [`TerrainError`] when the ground grid cannot be built.
    pub fn terrain_fields(&self, sun: &SolarSpec) -> Result<Fields, TerrainError> {
        let ground = self
            .document()
            .natural_ground(self.layout(), FIELD_SPACING_M)?;
        Ok(compute_fields(&ground, sun))
    }
}

impl Editor {
    /// The preview overlay of `kind` over the natural ground: [`Editor::terrain_fields`]
    /// coloured, without the ground within [`OVERLAY_ROAD_CLEARANCE_M`] of the road's edge.
    ///
    /// # Errors
    /// [`TerrainError`] when the ground grid cannot be built.
    pub fn terrain_field_overlay(
        &self,
        kind: OverlayKind,
        sun: &SolarSpec,
    ) -> Result<OverlayMesh, TerrainError> {
        // Fields and ground share one grid; the road's corridor is left out.
        let layout = self.layout();
        let ground = self.document().natural_ground(layout, FIELD_SPACING_M)?;
        let fields = compute_fields(&ground, sun);
        let field = match kind {
            OverlayKind::Wetness => &fields.twi,
            OverlayKind::Sun => &fields.solar,
        };
        let clear = |x: f64, z: f64| {
            // Plan y is world -z.
            let (s, offset) = layout.position_of(x, -z, None);
            offset.abs() > layout.track_at(s).half_width + OVERLAY_ROAD_CLEARANCE_M
        };
        Ok(overlay_mesh(&ground, field, kind, &clear))
    }
}

#[cfg(test)]
mod tests;
