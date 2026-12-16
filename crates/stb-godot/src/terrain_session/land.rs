//! The preview's natural ground from the document's land terrain points (ground model,
//! L 3/4) and terrain curves: the flat plane plus every point's bump and every curve's
//! ridge or valley, plus the generated relief (T-042), on the imported real ground (T-058)
//! when there is one, sampled at each grid node, so the 3D preview shows the same hills
//! the export builds.

use stb_core::ground::{ImportedGround, LandBlend, Landform, Relief, TerrainCurve, TerrainPoint};
use stb_core::terrain::ConformSpec;

use super::{PREVIEW_SINK_M, TerrainSession};

/// How the preview fits its ground to the road before the track's falloff settings:
/// the core's defaults with the preview's own deeper sink under the road.
pub(super) fn preview_conform() -> ConformSpec {
    ConformSpec {
        sink_m: PREVIEW_SINK_M,
        ..ConformSpec::default()
    }
}

/// What the preview's natural ground is built from, kept to tell when it changes.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct LandInputs {
    /// The terrain points (ground model, L 3/4).
    points: Vec<TerrainPoint>,
    /// The terrain curves.
    curves: Vec<TerrainCurve>,
    /// The generated relief (T-042), or None.
    relief: Option<Relief>,
    /// The imported real ground (T-058), or None.
    imported: Option<ImportedGround>,
}

impl TerrainSession {
    /// Uses `points` and `curves` for the natural ground. When they differ from the last
    /// ones the natural ground is rebuilt from them (dropping brush sculpting) and refitted
    /// to the road; returns the indexes of the tiles whose shown ground changed.
    pub fn set_land(&mut self, points: &[TerrainPoint], curves: &[TerrainCurve]) -> Vec<usize> {
        // Nothing to do when the points and curves are unchanged.
        if self.sources.points == points && self.sources.curves == curves {
            return Vec::new();
        }
        self.sources.points = points.to_vec();
        self.sources.curves = curves.to_vec();
        let before = self.shown.clone();
        self.apply_land();
        self.reconform();
        self.changed_tiles(before.as_ref())
    }

    /// Uses `relief` (None for none) for the natural ground's generated relief. When it
    /// differs from the last one the natural ground is rebuilt (dropping brush sculpting)
    /// and refitted to the road; returns the indexes of the tiles whose shown ground changed.
    pub fn set_relief(&mut self, relief: Option<Relief>) -> Vec<usize> {
        // Nothing to do when the relief is unchanged.
        if self.sources.relief == relief {
            return Vec::new();
        }
        self.sources.relief = relief;
        let before = self.shown.clone();
        self.apply_land();
        self.reconform();
        self.changed_tiles(before.as_ref())
    }

    /// Uses `imported` (None for the flat plane) as the real ground under the natural
    /// ground (T-058). When it differs from the last one the natural ground is rebuilt
    /// (dropping brush sculpting) and refitted to the road; returns the indexes of the
    /// tiles whose shown ground changed.
    pub fn set_imported(&mut self, imported: Option<&ImportedGround>) -> Vec<usize> {
        // Nothing to do when it is unchanged (the shared grid makes this cheap).
        if self.sources.imported.as_ref() == imported {
            return Vec::new();
        }
        self.sources.imported = imported.cloned();
        let before = self.shown.clone();
        self.apply_land();
        self.reconform();
        self.changed_tiles(before.as_ref())
    }

    /// Uses the track's falloff settings `blend` for fitting the ground to the road (T-164).
    /// When they change, the shown ground is refitted; returns the indexes of the tiles
    /// whose shown ground changed.
    pub fn set_land_blend(&mut self, blend: LandBlend) -> Vec<usize> {
        // The preview keeps its own sink under the road.
        let conform = blend.conform(preview_conform());
        if conform == self.conform {
            return Vec::new();
        }
        self.conform = conform;
        let before = self.shown.clone();
        self.reconform();
        self.changed_tiles(before.as_ref())
    }

    /// Sets every natural grid node to the land's height there.
    pub(super) fn apply_land(&mut self) {
        let Some(natural) = self.natural.as_mut() else {
            return;
        };
        let inputs = &self.sources;
        let land = Landform::with_curves(&inputs.points, &inputs.curves)
            .with_relief(inputs.relief)
            .with_imported(inputs.imported.as_ref());
        let spec = *natural.spec();
        for row in 0..spec.rows {
            for col in 0..spec.cols {
                // Plan north is world -z.
                let p = natural.node_position(col, row);
                natural.set_height(col, row, land.height_at((p.x, -p.z)));
            }
        }
    }
}

#[cfg(test)]
mod tests;
