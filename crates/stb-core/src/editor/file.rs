//! Opening and saving `.stbtrack` files (TRK-9, TRK-19) in the web app's format, so
//! files move freely between the two. Element ids, the background photo and embedded
//! images are kept as read, and the racing line edits are read into the document, so
//! saving here loses nothing.

use std::fmt;

use serde_json::{Map, Value, json};

use super::document::{Document, FileMeta};
use super::line_edits::LineEdits;
use crate::layout::{FileError, TrackSpec, migrate_chicanes, parse_track_file};

/// App file envelope name and version written.
const APP_FILE_FORMAT: &str = "stb-file";
/// App file version written.
const APP_FILE_VERSION: u64 = 1;
/// Save envelope name.
const SAVE_FORMAT: &str = "stb-track";
/// Save version written (2 added the optional racing line fields).
const SAVE_VERSION: u64 = 2;
/// Kind of app file written: a track, not a whole scenario.
const APP_FILE_KIND: &str = "track";
/// Save fields owned by the envelope or the layout, which are not extras.
const SAVE_OWN_FIELDS: [&str; 3] = ["format", "version", "track"];
/// Name used for a file that has none.
const UNNAMED: &str = "Untitled track";

/// Why a file could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenError(pub FileError);

impl fmt::Display for OpenError {
    /// The reader's one-line description.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for OpenError {}

/// A string field of a JSON object, if present.
fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// The element ids listed in a save's track, in order (empty strings where missing).
fn element_ids(save: &Value) -> Vec<String> {
    let elements = save.pointer("/track/elements").and_then(Value::as_array);
    elements.map_or_else(Vec::new, |list| {
        list.iter()
            .map(|e| text(e, "id").unwrap_or_default())
            .collect()
    })
}

/// Takes the land's shape out of `doc`'s extra fields: terrain points and curves, the
/// falloff settings, the generated relief (T-042) and the imported ground (T-058). Each
/// is kept only when it reads
/// and is within range; otherwise it stays an extra and the track goes without.
fn take_land(doc: &mut Document) {
    let extras = &mut doc.meta.scenario_extras;
    doc.terrain = super::terrain::take_terrain(extras);
    doc.terrain_curves = super::terrain_curves::take_curves(extras);
    doc.land_blend = super::land_blend::take_land_blend(extras);
    doc.land_shape = super::land_shape::take_land_shape(extras);
    doc.relief = super::terrain_relief::take_relief(extras);
    doc.imported = super::terrain_import::take_import(extras);
}

/// Takes the kerbs, walls, tree bands and structures out of the extras, each only when
/// it reads and sits on this track.
fn take_placed_things(doc: &mut Document) {
    let extras = &mut doc.meta.scenario_extras;
    // Kerbs, only when every end sits on this track.
    doc.kerbs = super::kerbs::take_kerbs(extras, &doc.ids);
    // Walls, only when every one is good and sits on this track.
    doc.walls = super::wall::take_walls(extras, &doc.ids);
    // Walls drawn by map points, when they read and check (T-278).
    doc.free_walls = super::free_wall::take_free_walls(extras);
    // Edge trims, only when they are good and sit on this track.
    doc.edge_trims = super::trim::take_edge_trims(extras, &doc.ids);
    // Tree bands likewise (T-043).
    doc.trees = super::trees::take_tree_bands(extras, &doc.ids);
    // Placed structures, when they read and are within their limits (T-047).
    doc.assets = super::custom_assets::take_assets(extras);
    doc.images = super::decor_images::take_images(extras);
    doc.structures = super::structures::take_structures(extras);
    // A custom item whose mesh did not read has nothing to draw, so it is left out.
    doc.drop_orphans();
}

/// Opens an app file or bare save as a document.
///
/// # Errors
/// [`OpenError`] when the file is too large, malformed or unsupported.
pub fn open_file(text_in: &str) -> Result<Document, OpenError> {
    // The layout reader checks size, envelopes and versions first.
    let mut track: TrackSpec = parse_track_file(text_in).map_err(OpenError)?;
    // A width outside the editor's range is brought into it rather than refusing the file.
    super::patch::clamp_widths(&mut track);
    // The reader has already checked this is JSON, so parsing it again cannot fail.
    let mut root: Value = serde_json::from_str(text_in).unwrap_or_default();
    let app = root.get("scenario").is_some();
    let mut save = if app {
        root.get_mut("scenario")
            .map(Value::take)
            .unwrap_or_default()
    } else {
        root.take()
    };
    // Older saves may hold chicanes, which become straights and corners (U-37); the same
    // conversion as the layout reader's, so ids and anchored places agree with the track.
    migrate_chicanes(&mut save);
    let ids = element_ids(&save);
    // Everything in the save besides the envelope and layout is kept for saving back.
    let mut scenario_extras: Map<String, Value> = match save {
        Value::Object(fields) => fields
            .into_iter()
            .filter(|(k, _)| !SAVE_OWN_FIELDS.contains(&k.as_str()))
            .collect(),
        _ => Map::new(),
    };
    // The racing line edits are the editor's own; whatever else is left is kept as read.
    let line = LineEdits::take_from(&mut scenario_extras);
    let start = super::start::take_start(&mut scenario_extras);
    let start_line_m = super::start::take_start_line(&mut scenario_extras);
    let meta = FileMeta {
        name: text(&root, "name").unwrap_or_default(),
        description: text(&root, "description"),
        created_at: text(&root, "createdAt"),
        scenario_extras,
        assets: root.get("assets").cloned(),
    };
    let mut doc = Document::from_track(track, ids, meta);
    doc.line = line;
    doc.start = start;
    doc.start_line_m = start_line_m;
    // The pit lane is taken only when it fits this track's elements; otherwise it stays an extra.
    doc.pit = super::pit_lane::take_pit_lane(&mut doc.meta.scenario_extras, &doc.ids);
    // Elevation points likewise, only when every one sits on this track.
    doc.elevation = super::elevation::take_elevation(&mut doc.meta.scenario_extras, &doc.ids);
    // Profile slices and the default profile likewise.
    doc.slices = super::profile::take_slices(&mut doc.meta.scenario_extras, &doc.ids);
    doc.default_profile = super::profile::take_default(&mut doc.meta.scenario_extras);
    // And off-track areas, only when every station sits on this track.
    doc.runoff = super::runoff::take_runoff(&mut doc.meta.scenario_extras, &doc.ids);
    // The land's shape: world positions and settings, so they only need to read and check.
    take_land(&mut doc);
    take_placed_things(&mut doc);
    // The grid design, only when it reads and is within its limits.
    doc.grid = super::grid::take_grid(&mut doc.meta.scenario_extras);
    // The picker details, when they read.
    doc.details = super::details::take_details(&mut doc.meta.scenario_extras);
    // Sector lines likewise; a missing or bad field means automatic timing.
    doc.sectors = super::sectors::take_sector_lines(&mut doc.meta.scenario_extras, &doc.ids);
    // A separate timing line, when it reads and sits on this track.
    doc.timing_line = super::timing_line::take_timing_line(&mut doc.meta.scenario_extras, &doc.ids);
    take_naming_sky_and_kind(&mut doc);
    // The background photo, with its image moved out of the kept assets.
    doc.photo = super::photo::take_photo(&mut doc.meta.scenario_extras, &mut doc.meta.assets);
    Ok(doc)
}

/// Takes the corner names, the sky settings and whether the track is point-to-point
/// out of `doc`'s extra fields.
fn take_naming_sky_and_kind(doc: &mut Document) {
    // Point-to-point (T-071), when the field is a true or false value; a closed layout
    // wins, as `set_closed` would have it, so a file never loads as both.
    doc.point_to_point = super::point_to_point::take_point_to_point(&mut doc.meta.scenario_extras)
        && !doc.track().closed;
    // The sky and light settings, when they read and are within range.
    doc.sky = super::sky::take_sky(&mut doc.meta.scenario_extras);
    // The ground material, when it names a known one (T-216), and its picked colour.
    doc.ground = crate::texture::GroundLook::new(
        super::ground_material::take_ground_material(&mut doc.meta.scenario_extras),
        super::ground_material::take_ground_colour(&mut doc.meta.scenario_extras),
    );
    // The white edge line, when the field is a true or false value (T-231).
    doc.edge_lines = super::edge_lines::take_edge_lines(&mut doc.meta.scenario_extras);
    // The road's bridge settings, when they read and are in range (T-220).
    doc.road_bridge = super::road_bridge::take_road_bridge(&mut doc.meta.scenario_extras);
    // The road's tunnel settings, likewise (T-192).
    doc.road_tunnel = super::road_tunnel::take_road_tunnel(&mut doc.meta.scenario_extras);
    // Corner names, those that sit on this track's elements.
    doc.corner_names =
        super::corner_names::take_corner_names(&mut doc.meta.scenario_extras, &doc.ids);
}

impl Document {
    /// The elements as save values, each with its id first, as the web app does.
    fn elements_json(&self) -> Vec<Value> {
        self.track
            .elements
            .iter()
            .zip(&self.ids)
            .map(|(e, id)| {
                let mut fields = Map::new();
                fields.insert("id".to_owned(), json!(id));
                if let Ok(Value::Object(rest)) = serde_json::to_value(e) {
                    fields.extend(rest);
                }
                Value::Object(fields)
            })
            .collect()
    }

    /// The document as a `.stbtrack` app file. `name` replaces the file's name when not
    /// empty; `now` (ISO 8601) is the creation time for a file that has none.
    #[must_use]
    pub fn to_file_text(&self, name: &str, now: &str) -> String {
        let elements = self.elements_json();
        let mut track = serde_json::to_value(&self.track).unwrap_or_default();
        track["elements"] = Value::Array(elements);
        let mut save = Map::new();
        save.insert("format".to_owned(), json!(SAVE_FORMAT));
        save.insert("version".to_owned(), json!(SAVE_VERSION));
        save.insert("track".to_owned(), track);
        save.extend(self.meta.scenario_extras.clone());
        self.line.write_into(&mut save);
        self.write_start(&mut save);
        self.write_pit_lane(&mut save);
        self.write_elevation(&mut save);
        self.write_profile(&mut save);
        self.write_runoff(&mut save);
        self.write_terrain(&mut save);
        self.write_terrain_curves(&mut save);
        self.write_land_blend(&mut save);
        self.write_land_shape(&mut save);
        self.write_relief(&mut save);
        self.write_imported_ground(&mut save);
        self.write_kerbs(&mut save);
        self.write_walls(&mut save);
        self.write_free_walls(&mut save);
        self.write_edge_trims(&mut save);
        self.write_tree_bands(&mut save);
        self.write_structures(&mut save);
        self.write_assets(&mut save);
        self.write_images(&mut save);
        self.write_grid(&mut save);
        self.write_details(&mut save);
        self.write_sector_lines(&mut save);
        self.write_timing_line(&mut save);
        self.write_sky(&mut save);
        self.write_ground_material(&mut save);
        self.write_edge_lines(&mut save);
        self.write_road_bridge(&mut save);
        self.write_road_tunnel(&mut save);
        self.write_corner_names(&mut save);
        self.write_point_to_point(&mut save);
        self.write_photo(&mut save);
        self.envelope(name, now, Value::Object(save)).to_string()
    }

    /// The app file envelope around a save.
    fn envelope(&self, name: &str, now: &str, save: Value) -> Value {
        let name = [name.trim(), self.meta.name.trim(), UNNAMED]
            .into_iter()
            .find(|n| !n.is_empty())
            .unwrap_or(UNNAMED);
        let mut file = json!({
            "format": APP_FILE_FORMAT,
            "version": APP_FILE_VERSION,
            "kind": APP_FILE_KIND,
            "name": name,
            "createdAt": self.meta.created_at.as_deref().unwrap_or(now),
        });
        file["scenario"] = save;
        if let Some(description) = &self.meta.description {
            file["description"] = json!(description);
        }
        if let Some(assets) = self.assets_value() {
            file["assets"] = assets;
        }
        file
    }
}

#[cfg(test)]
mod tests;
