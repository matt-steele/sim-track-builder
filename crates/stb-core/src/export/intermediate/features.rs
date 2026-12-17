//! The things placed along the road: kerbs, walls and tree bands, with the stations the
//! editor placed them by and the lap range they cover.

use serde_json::{Value, json};

use super::laps::Laps;
use super::numbers::name_of;
use crate::editor::Editor;
use crate::export::{ExportError, ExportSpec};

/// The kerbs, with the lap range the exporter built each over. `spec` holds the built
/// kerb spans, in the document's order.
///
/// # Errors
/// [`ExportError::BadSetting`] when a kerb's station is not on the layout.
pub fn kerbs(editor: &Editor, laps: &Laps, spec: &ExportSpec) -> Result<Vec<Value>, ExportError> {
    let spans = &spec.scene.kerbs.spans;
    editor
        .document()
        .kerbs()
        .iter()
        .zip(spans)
        .map(|(kerb, span)| {
            // The exporter's own span gives the range, so a kerb over the start line wraps.
            let range = laps.span(span.start_s, span.length_m);
            Ok(json!({
                "id": kerb.id,
                "side": name_of(&kerb.side),
                "profile": name_of(&kerb.profile),
                "widthM": kerb.width_m,
                "heightM": kerb.height_m,
                "start": laps.track_ref(&kerb.start)?,
                "end": laps.track_ref(&kerb.end)?,
                "sRange": range,
            }))
        })
        .collect()
}

/// The walls.
///
/// # Errors
/// [`ExportError::BadSetting`] when a wall's station is not on the layout.
pub fn walls(editor: &Editor, laps: &Laps) -> Result<Vec<Value>, ExportError> {
    editor
        .document()
        .walls()
        .iter()
        .map(|wall| {
            Ok(json!({
                "id": wall.id,
                "side": name_of(&wall.side),
                "kind": name_of(&wall.kind),
                "offsetM": wall.offset_m,
                "heightM": wall.height_m,
                "start": laps.track_ref(&wall.start)?,
                "end": laps.track_ref(&wall.end)?,
                "sRange": laps.range(&wall.start, &wall.end)?,
            }))
        })
        .collect()
}

/// The tree bands (the scenery rules; the trees themselves are meshes in the kn5).
///
/// # Errors
/// [`ExportError::BadSetting`] when a band's station is not on the layout.
pub fn scenery(editor: &Editor, laps: &Laps) -> Result<Vec<Value>, ExportError> {
    editor
        .document()
        .tree_bands()
        .iter()
        .map(|band| {
            Ok(json!({
                "id": band.id,
                "side": name_of(&band.side),
                "fromRoadM": band.from_road_m,
                "depthM": band.depth_m,
                "clearM": band.clear_m,
                "densityPerHa": band.density_per_ha,
                "minSpacingM": band.min_spacing_m,
                "heightScale": band.height_scale,
                "seed": band.seed,
                "mix": name_of(&band.mix),
                "sRange": laps.range(&band.start, &band.end)?,
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests;
