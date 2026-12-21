//! The things placed along the road: kerbs, walls and tree bands, and the structures placed anywhere, with the stations the
//! editor placed them by and the lap range they cover.

use serde_json::{Value, json};

use super::laps::Laps;
use super::numbers::{DISTANCE_DIGITS, name_of, round};
use crate::editor::{Document, Editor};
use crate::export::{ExportError, ExportSpec};
use crate::kn5::{Kn5, NodeKind};
use crate::scenery::custom::custom_mesh_prefix;
use crate::scenery::library::{self, Lod};
use crate::scenery::{
    DecorCategory, DecorOrigin, Structure, StructureKind, structure_mesh_names,
    structure_mesh_names_lod,
};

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

/// Key of a wall's energy diffusion layer count in the document.
const WALL_LAYERS_KEY: &str = "layers";
/// Key of a wall's advertising surface switch in the document.
const WALL_AD_KEY: &str = "adSurface";

/// The walls (a metal barrier with energy diffusion layers carries `layers`, and `adSurface`
/// when its outer layer has the advertising surface).
///
/// # Errors
/// [`ExportError::BadSetting`] when a wall's station is not on the layout.
pub fn walls(editor: &Editor, laps: &Laps) -> Result<Vec<Value>, ExportError> {
    editor
        .document()
        .walls()
        .iter()
        .map(|wall| {
            // Step 1: the fields every wall has.
            let mut json = json!({
                "id": wall.id,
                "side": name_of(&wall.side),
                "kind": name_of(&wall.kind),
                "offsetM": wall.offset_m,
                "heightM": wall.height_m,
                "start": laps.track_ref(&wall.start)?,
                "end": laps.track_ref(&wall.end)?,
                "sRange": laps.range(&wall.start, &wall.end)?,
            });
            // Step 2: the energy diffusion layers, only when the wall has them (schema 0.1.6).
            if wall.layers > 0 {
                json[WALL_LAYERS_KEY] = json!(wall.layers);
            }
            if wall.ad {
                json[WALL_AD_KEY] = json!(true);
            }
            Ok(json)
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

/// The placed structures the export stood on ground, with the `.kn5` meshes standing in
/// for each (the structures the exporter left out, with no ground under them, are not
/// listed). The base height is read back from the meshes, so it is what the sim loads.
/// Only the structures category: the other decor is in [`decor`].
#[must_use]
pub fn structures(editor: &Editor, kn5: &Kn5) -> Vec<Value> {
    placed(editor, kn5, false)
}

/// Every decor item the export stood on ground (T-270): the structures as in
/// [`structures`], plus signs, marshal furniture and lights, each with its category, who
/// placed it, whether it is locked and, for a sign, its face. The Blender stage places
/// strictly by this list.
#[must_use]
pub fn decor(editor: &Editor, kn5: &Kn5) -> Vec<Value> {
    placed(editor, kn5, true)
}

/// The items on the ground, as contract entries; `all` adds the decor categories and the
/// fields that describe them.
fn placed(editor: &Editor, kn5: &Kn5, all: bool) -> Vec<Value> {
    // Step 1: every mesh's lowest vertex, by name.
    let lows: Vec<(&str, f64)> = kn5
        .root
        .walk()
        .into_iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Mesh(mesh) => Some((node.name.as_str(), lowest(mesh.vertices.iter()))),
            NodeKind::Dummy { .. } => None,
        })
        .collect();
    // Step 2: one entry per item whose meshes are all there.
    editor
        .document()
        .structures()
        .iter()
        .filter(|s| all || s.kind.category() == DecorCategory::Structures)
        .filter_map(|s| {
            let names = mesh_names(s, &lows);
            let bases: Vec<f64> = names
                .iter()
                .map(|n| lows.iter().find(|(m, _)| m == n).map(|(_, y)| *y))
                .collect::<Option<_>>()?;
            // The boxes all start at the base, so the lowest of them is it.
            let base = bases.into_iter().fold(f64::MAX, f64::min);
            let mut entry = json!({
                "id": s.id,
                "kind": s.kind.name(),
                "position": [round(s.x, DISTANCE_DIGITS), round(base, DISTANCE_DIGITS), round(s.z, DISTANCE_DIGITS)],
                "rotationDeg": s.rotation_deg,
                "widthM": s.width_m,
                "depthM": s.depth_m,
                "heightM": s.height_m,
                "collides": s.collides && s.kind != StructureKind::Custom,
                "meshes": names,
            });
            if all {
                describe(s, editor.document(), &mut entry);
            }
            Some(entry)
        })
        .collect()
}

/// The names of the `.kn5` meshes standing in for `s`, from the `lows` that hold every
/// mesh's name. A box item's are fixed by its kind; a custom item's are all those under
/// its prefix, as how many its mesh was cut into is only known to the exporter.
fn mesh_names(s: &Structure, lows: &[(&str, f64)]) -> Vec<String> {
    if s.kind != StructureKind::Custom {
        return structure_mesh_names(s);
    }
    let prefix = custom_mesh_prefix(s);
    lows.iter()
        .filter(|(name, _)| name.starts_with(&prefix))
        .map(|(name, _)| (*name).to_owned())
        .collect()
}

/// Adds the decor-only fields of `s` to its contract `entry`; `doc` holds the meshes and
/// pictures the person loaded, which are named here.
fn describe(s: &Structure, doc: &Document, entry: &mut Value) {
    entry["category"] = json!(s.kind.category().name());
    entry["origin"] = json!(if s.origin == DecorOrigin::Auto {
        "auto"
    } else {
        "hand"
    });
    entry["locked"] = json!(s.locked);
    if let Some(face) = &s.face {
        entry["face"] = json!(face);
        // A picture is named, not embedded: the .kn5 already carries it as the texture.
        if let Some(picture) = face.image.as_ref().and_then(|i| doc.image(i)) {
            entry["face"]["image"] = json!({ "id": picture.id, "name": picture.name });
        }
    }
    // A library model names itself, where its low variant switches in and that variant's meshes.
    if let Some(m) = s.model.as_deref().and_then(library::model) {
        entry["model"] = json!({
            "id": m.id,
            "swapDistanceM": m.swap_distance_m,
            "lowMeshes": structure_mesh_names_lod(s, Lod::Low),
        });
    }
    // A custom item names the mesh the person loaded; it is drawn as is.
    if let Some(asset) = s.asset.as_ref().and_then(|a| doc.asset(a)) {
        entry["asset"] = json!({ "id": asset.id, "name": asset.mesh.name });
    }
}

/// The lowest height among `vertices`.
fn lowest<'a>(vertices: impl Iterator<Item = &'a crate::kn5::Vertex>) -> f64 {
    vertices
        .map(|v| f64::from(v.position[1]))
        .fold(f64::MAX, f64::min)
}

#[cfg(test)]
mod tests;
