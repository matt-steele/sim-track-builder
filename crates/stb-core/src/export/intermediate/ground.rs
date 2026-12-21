//! The track's place in the world: its details, the terrain, the sky and the pit lane.

use serde_json::{Map, Value, json};

use super::numbers::{DIRECTION_DIGITS, DISTANCE_DIGITS, POSITION_DIGITS, point, round, vec3};
use crate::biome::BIOME_KEY;
use crate::editor::Editor;
use crate::editor::ExportDetail;
use crate::ground::{ImportedGround, TerrainCurve};
use crate::performance::{OVERRIDES_KEY, PERFORMANCE_PRESET_KEY};

/// Name of the sidecar file holding the height grid.
pub const HEIGHTMAP_FILE: &str = "terrain_heights_f32le.bin";
/// Encoding name of the height grid file.
pub const HEIGHTMAP_FORMAT: &str = "f32le";
/// The details of a track that the contract carries; the others are the exporter's own.
const DETAIL_FIELDS: [&str; 6] = [
    "author",
    "city",
    "country",
    "description",
    "tags",
    "version",
];

/// The terrain: generated relief, terrain points and curves, and the imported height
/// grid. The grid's bytes (float32 little-endian) come back with it when there is one.
#[must_use]
pub fn terrain(editor: &Editor) -> (Value, Option<Vec<u8>>) {
    let doc = editor.document();
    let mut out = Map::new();
    // Step 1: the generated relief, when there is some.
    if let Some(r) = doc.relief() {
        out.insert(
            "relief".into(),
            json!({"heightM": r.height_m, "featureM": r.feature_m, "roughness": r.roughness, "seed": r.seed}),
        );
    }
    // Step 2: the points and curves the author drew.
    let points: Vec<Value> = doc
        .terrain_points()
        .iter()
        .map(|p| json!({"id": p.id, "x": p.x, "z": p.z, "heightM": p.height_m, "radiusM": p.radius_m}))
        .collect();
    out.insert("points".into(), json!(points));
    let curves: Vec<Value> = doc.terrain_curves().iter().map(curve).collect();
    out.insert("curves".into(), json!(curves));
    // Step 3: the imported height grid, and where it came from.
    let (source, bytes) = match editor.document().imported_ground() {
        Some(g) => {
            out.insert("heightmap".into(), heightmap(g));
            (
                json!({"kind": "imported", "name": g.source}),
                Some(height_bytes(g)),
            )
        }
        None => (json!({"kind": relief_kind(editor)}), None),
    };
    out.insert("source".into(), source);
    (Value::Object(out), bytes)
}

/// `relief` when the track has generated relief, else `none`.
fn relief_kind(editor: &Editor) -> &'static str {
    if editor.document().relief().is_some() {
        "relief"
    } else {
        "none"
    }
}

/// One terrain curve.
fn curve(c: &TerrainCurve) -> Value {
    let points: Vec<Value> = c
        .points
        .iter()
        .map(|q| json!({"x": q.x, "z": q.z, "heightM": q.height_m}))
        .collect();
    json!({"id": c.id, "falloffM": c.falloff_m, "topWidthM": c.top_width_m, "points": points})
}

/// The height grid's description: its size, spacing and south-west corner (east, north).
fn heightmap(g: &ImportedGround) -> Value {
    let origin = [g.grid.origin.0 + g.shift.0, g.grid.origin.1 + g.shift.1];
    json!({
        "file": HEIGHTMAP_FILE,
        "format": HEIGHTMAP_FORMAT,
        "cols": g.grid.cols,
        "rows": g.grid.rows,
        "spacingM": g.grid.spacing_m,
        "originM": [round(origin[0], DISTANCE_DIGITS), round(origin[1], DISTANCE_DIGITS)],
    })
}

/// The grid's heights relative to the datum, as float32 little-endian, row by row from
/// the south-west node.
fn height_bytes(g: &ImportedGround) -> Vec<u8> {
    g.grid
        .levels
        .iter()
        .flat_map(|level| {
            let height = g.grid.low_m + f64::from(*level) * g.grid.step_m - g.datum_m;
            (height as f32).to_le_bytes()
        })
        .collect()
}

/// The sky settings. The place goes in `meta.geo` too.
#[must_use]
pub fn sky(editor: &Editor) -> Value {
    // Serialise, then drop what the contract does not carry: the HDRI image's settings
    // and a place that is not set.
    let mut sky = serde_json::to_value(editor.document().sky()).unwrap_or(Value::Null);
    if let Some(map) = sky.as_object_mut() {
        map.remove("hdri");
        if map.get("location").is_some_and(Value::is_null) {
            map.remove("location");
        }
    }
    sky
}

/// Scenario field holding the environment's look settings (post-processing and light
/// strength), kept by the editor as an extra it does not edit.
pub const LOOK_FIELD: &str = "look";

/// Scenario field holding the terrain colour-patch settings (`groundLook` in the intermediate
/// document), kept by the editor as an extra it does not edit.
pub const GROUND_LOOK_FIELD: &str = "groundLook";

/// The scenario extra called `field`, when it is an object. Anything else is ignored.
fn object_extra(editor: &Editor, field: &str) -> Option<Value> {
    // Step 1: read the extra the track file carries, step 2: keep objects only.
    editor
        .document()
        .meta()
        .scenario_extras
        .get(field)
        .filter(|value| value.is_object())
        .cloned()
}

/// The look settings the track file carries, when it has some, for the Blender stage and the
/// `.stbg` export to pass on. Anything that is not an object is ignored.
#[must_use]
pub fn look(editor: &Editor) -> Option<Value> {
    object_extra(editor, LOOK_FIELD)
}

/// The terrain colour-patch settings the track file carries, when it has some, for the Blender
/// stage's ground colour map. Anything that is not an object is ignored.
#[must_use]
pub fn ground_look(editor: &Editor) -> Option<Value> {
    object_extra(editor, GROUND_LOOK_FIELD)
}

/// The track's details for the picker, with the ones the contract carries.
#[must_use]
pub fn details(editor: &Editor) -> Value {
    let all = serde_json::to_value(editor.document().details()).unwrap_or(Value::Null);
    let mut picked: Map<String, Value> = DETAIL_FIELDS
        .iter()
        .filter_map(|k| all.get(*k).map(|v| ((*k).to_owned(), v.clone())))
        .collect();
    // The performance choice goes with them: the Blender stage reads it from here.
    let details = editor.document().details();
    picked.insert(
        PERFORMANCE_PRESET_KEY.to_owned(),
        json!(details.preset_name()),
    );
    // The biome goes only when one is picked, so Auto exports as before.
    if !details.biome.is_empty() {
        picked.insert(BIOME_KEY.to_owned(), json!(details.biome));
    }
    if !details.performance_overrides.is_empty() {
        picked.insert(OVERRIDES_KEY.to_owned(), all[OVERRIDES_KEY].clone());
    }
    Value::Object(picked)
}

/// The pit lane, when the track has one: its road's frames and its boxes.
#[must_use]
pub fn pit_lane(editor: &Editor, detail: &ExportDetail, boxes: &[Value]) -> Option<Value> {
    let scene = detail.spec.scene.pit.as_ref()?;
    let spec = editor.document().pit_lane()?;
    let path: Vec<Value> = scene
        .lane
        .frames()
        .iter()
        .map(|f| {
            json!({
                "p": point(f.position),
                "forward": vec3([f.forward.x, f.forward.y, f.forward.z], DIRECTION_DIGITS),
                "halfWidthLeft": round(f.half_width_left, POSITION_DIGITS),
                "halfWidthRight": round(f.half_width_right, POSITION_DIGITS),
            })
        })
        .collect();
    let width = spec.elements.first().map_or(0.0, |e| e.spec.width_m());
    Some(json!({
        "widthM": width,
        "speedLimitKmh": spec.limiter.speed_kmh,
        "path": path,
        "boxes": boxes,
    }))
}

#[cfg(test)]
mod tests;
