//! The contract document for the Blender Toolkit (T-244): one JSON file holding the
//! layout, the road the core resolved from it and the markers the sim reads, in the
//! shape of `docs/schema/stb-intermediate/`. Everything here only reads an export that
//! was already built, so what it describes is what the sim loads.

mod aerial;
mod areas;
mod features;
mod ground;
mod laps;
mod markers;
mod numbers;
mod racing_line;
mod road;

use serde_json::{Value, json};

pub use aerial::AERIAL_SUFFIX;
pub use ground::{HEIGHTMAP_FILE, HEIGHTMAP_FORMAT};
pub use markers::{PHYSICS_PATTERN, is_physics_name};

use crate::editor::ExportDetail;
use crate::editor::{BuiltTrack, Editor};
use crate::export::{ExportError, TrackFile};
use laps::Laps;
use numbers::{DISTANCE_DIGITS, round};

/// The schema's name, written in `schema.name`.
pub const SCHEMA_NAME: &str = "stb-intermediate";
/// The schema version the document follows, `schema.version`.
pub const SCHEMA_VERSION: &str = "0.1.5";
/// What the document calls its generator.
pub const GENERATOR_NAME: &str = "sim-track-builder stb-core";
/// Where the surfaces file is inside the AC folder.
const SURFACES_PATH: &str = "data/surfaces.ini";
/// How far the visual road may sit from the physics road, metres; more is a build failure.
pub const HEIGHT_TOLERANCE_M: f64 = 0.01;
/// Note on how the centreline samples are spaced.
const SPACING_NOTE: &str = "Thinned export frames: tight in bends and over crests, up to 2 m apart on plain stretches. Closed lap: the last sample is not repeated at s = lapLengthM.";

/// The contract document and the files that go beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct Intermediate {
    /// The JSON document.
    pub document: Value,
    /// The height grid the document's `terrain.heightmap` names (float32 little-endian),
    /// when the track has imported ground.
    pub heights: Option<Vec<u8>>,
    /// The aerial photo's image file, which the document's `aerialPhoto` names, when the
    /// track has a photo whose image is held in the save.
    pub aerial: Option<TrackFile>,
}

/// The contract document for an export that was just built from `editor`.
///
/// # Errors
/// [`ExportError`] when a place on the layout cannot be found, an area cannot be
/// resolved, or the built `.kn5` cannot be read back.
pub fn intermediate(
    editor: &Editor,
    built: &BuiltTrack,
    detail: &ExportDetail,
) -> Result<Intermediate, ExportError> {
    // Step 1: read back what the sim will load, and measure the layout along the lap.
    let kn5 = markers::read_track_kn5(built)?;
    let laps = Laps::new(editor, &detail.road);
    let sector_ids: Vec<String> = editor
        .document()
        .sector_lines()
        .map(|lines| lines.iter().map(|l| l.id.clone()).collect())
        .unwrap_or_default();
    // Step 2: the terrain and its height grid.
    let (terrain, heights) = ground::terrain(editor);
    // Step 3: put every part together.
    let mut document = json!({
        "schema": {"name": SCHEMA_NAME, "version": SCHEMA_VERSION},
        "meta": meta(editor, built, &laps),
        "centreline": {"spacingNote": SPACING_NOTE, "samples": road::samples(&detail.road, &laps)},
        "elements": road::elements(editor, &laps),
        "kerbs": features::kerbs(editor, &laps, &detail.spec)?,
        "walls": features::walls(editor, &laps)?,
        "areas": areas::areas(editor, &laps, detail)?,
        "grid": markers::grid(&kn5),
        "timing": markers::timing(&kn5, &sector_ids),
        "terrain": terrain,
        "sky": ground::sky(editor),
        "scenery": features::scenery(editor, &laps)?,
        "structures": features::structures(editor, &kn5),
        "decor": features::decor(editor, &kn5),
        "physics": physics(built, &kn5),
    });
    // Step 4: the aerial photo only when the track has one.
    let aerial = aerial::aerial_photo(editor, &built.files.id).map(|(value, file)| {
        document["aerialPhoto"] = value;
        file
    });
    // Step 5: the racing line's g-loads, for the Blender side's wear and tyre work.
    if let Some(line) = racing_line::racing_line(&detail.ai_line, &detail.spec.ai) {
        document["racingLine"] = line;
    }
    // Step 6: the pit lane only when the track has one.
    if let Some(pit) = ground::pit_lane(editor, detail, &markers::pit_boxes(&kn5)) {
        document["pitLane"] = pit;
    }
    // Step 7: the environment's look settings only when the track file carries them.
    if let Some(look) = ground::look(editor) {
        document["look"] = look;
    }
    // Step 8: the terrain colour-patch settings, likewise only when the track file carries them.
    if let Some(ground_look) = ground::ground_look(editor) {
        document[ground::GROUND_LOOK_FIELD] = ground_look;
    }
    Ok(Intermediate {
        document,
        heights,
        aerial,
    })
}

/// The document's `meta`: the track, its lap and where the world is.
fn meta(editor: &Editor, built: &BuiltTrack, laps: &Laps) -> Value {
    let details = ground::details(editor);
    let mut meta = json!({
        "trackId": built.files.id,
        "displayName": editor.document().details().display_name,
        "units": "m",
        "up": "Y",
        "handedness": "kn5",
        "lapLengthM": round(laps.lap_m(), DISTANCE_DIGITS),
        "closed": laps.is_closed(),
        "direction": "forward",
        "generator": {"name": GENERATOR_NAME, "version": crate::VERSION},
        "details": details,
    });
    // The place on earth, when the track has one.
    if let Some(place) = editor.document().sky().location {
        meta["geo"] =
            json!({"latitudeDeg": place.latitude_deg, "longitudeDeg": place.longitude_deg});
    }
    meta
}

/// The document's `physics`: where the meshes are and how to tell the physics ones.
fn physics(built: &BuiltTrack, kn5: &crate::kn5::Kn5) -> Value {
    json!({
        "kn5": format!("{}.kn5", built.files.id),
        "meshNamePattern": PHYSICS_PATTERN,
        "surfacesIni": SURFACES_PATH,
        "heightToleranceM": HEIGHT_TOLERANCE_M,
        "meshes": markers::meshes(kn5),
    })
}

#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod tests;
