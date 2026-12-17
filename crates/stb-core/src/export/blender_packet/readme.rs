//! The README that goes in a packet: what each file is, the conventions the contract
//! uses, and what the Blender side does with it. Written from the document, so its
//! counts and names always match the files beside it.

use std::fmt::Write;

use serde_json::Value;

use super::{DOCUMENT_SUFFIX, SAVE_SUFFIX, ZIP_SUFFIX};
use crate::export::{HEIGHTMAP_FILE, SCHEMA_NAME, SCHEMA_VERSION, TrackFile};

/// What the contract's conventions are, for the Blender side.
const CONVENTIONS: &str = "\
- Positions are the kn5 world frame: metres, Y up, x east, z south (plan north is -z).
- `s` is metres from the start line (the `AC_START` line), in driving order. On a closed
  lap the last sample is not repeated at `s = lapLengthM`.
- `centreline.samples[].p` is the road surface centre and `side` is the unit vector to the
  left. `profile` (25 columns, `u` -1 right edge to +1 left edge) is given only where the
  road is not flat.
- Markers (`grid.slots`, `pitLane.boxes`, `timing.gates`, `grid.hotlapStart`) were read
  back from the dummy nodes of the exported kn5. Their `forward` is the matrix z row.
- `sRange` of kerbs, walls, elements and tree bands is a lap distance range; `to < from`
  means the range wraps over the start line.
- `areas[].outline[].p` is where the author put each boundary point, placed on the road
  frames. `areas[].resolved` is the boundary the core solved the ground from.
- `terrain.heightmap.originM` is the south-west node as plan (east, north); world z is
  minus north. Rows run south to north. Heights are float32 little-endian, metres,
  already relative to the datum.";

/// What the Blender side does with the packet.
const STEPS: &str = "\
1. Check `schema.version` has the major version you pin, read the JSON and validate it
   against the schema file in this folder.
2. Open the AC zip. Leave the physics meshes alone: names matching `physics.meshNamePattern`
   (such as `01ROAD1`, `01KERB235`, `01WALL1`) are listed in `physics.meshes`; hash them,
   do not rename or rebuild them. The visual-only meshes (`TREES_n`, `MARKS1`, the markers)
   may be replaced.
3. Rebuild the visual road from `centreline.samples` (with `profile` and element ids),
   conforming to the physics road within `physics.heightToleranceM`; kerbs, walls and areas
   from their ids and `sRange`.
4. Terrain from `terrain.heightmap` plus the physics ground; scatter may replace
   `scenery` bands.
5. When `aerialPhoto` is present, drape the image file it names over the terrain at the
   placement given there, as a reference or ground colour source.";

/// The README text for a packet whose contract is `document` and whose data files are `files`.
#[must_use]
pub fn readme_text(document: &Value, files: &[TrackFile]) -> String {
    let id = document["meta"]["trackId"].as_str().unwrap_or_default();
    let count = |key: &str| document[key].as_array().map_or(0, Vec::len);
    format!(
        "# {title}: Blender Toolkit work packet\n\n\
         Schema: **{SCHEMA_NAME} {SCHEMA_VERSION}**. Written by Sim Track Builder's \
         File > Export to > Export to Blender Toolkit (or `stb-export blender`).\n\n\
         ## Contents\n\n{table}\n\
         The contract has {samples} centreline samples over a {lap:.3} m lap, {elements} \
         elements, {kerbs} kerbs, {walls} walls and {areas} areas.\n\n\
         ## Conventions\n\n{CONVENTIONS}\n\n\
         ## What the Blender side does with it\n\n{STEPS}\n\n\
         ## Aerial photo\n\n{aerial}\n\
         The id of this track is `{id}`.\n",
        title = document["meta"]["displayName"]
            .as_str()
            .filter(|n| !n.is_empty())
            .unwrap_or(id),
        aerial = aerial_section(document),
        table = contents_table(id, files, document),
        samples = document["centreline"]["samples"]
            .as_array()
            .map_or(0, Vec::len),
        lap = document["meta"]["lapLengthM"].as_f64().unwrap_or_default(),
        elements = count("elements"),
        kerbs = count("kerbs"),
        walls = count("walls"),
        areas = count("areas"),
    )
}

/// The README's words on the aerial photo: where it is and where it came from, or that
/// the track has none.
fn aerial_section(document: &Value) -> String {
    match document["aerialPhoto"]["file"].as_str() {
        Some(file) => format!(
            "The track's aerial photo is `{file}`; `aerialPhoto` in the contract gives its \
             plan centre, size and turn so it can be draped over the terrain. It is the \
             author's own image and travels with the packet, so it is in the save too."
        ),
        None => "This track has no aerial photo.".to_owned(),
    }
}

/// A table of the packet's files and what each is.
fn contents_table(id: &str, files: &[TrackFile], document: &Value) -> String {
    let mut rows = String::from("| File | What it is |\n| --- | --- |\n");
    for file in files {
        let _ = writeln!(
            rows,
            "| `{}` | {} |",
            file.path,
            describe(id, &file.path, document)
        );
    }
    rows.push_str("| `README.md` | This file. |\n");
    rows.push_str("| `SHA256SUMS` | SHA-256 of every file above, for `sha256sum -c`. |\n");
    rows
}

/// What the file at `path` is.
fn describe(id: &str, path: &str, document: &Value) -> String {
    if path == format!("{id}{DOCUMENT_SUFFIX}") {
        "The contract document: the resolved centreline, elements, kerbs, walls, areas, pit lane, grid, timing, terrain, sky, tree bands and the physics mesh list.".to_owned()
    } else if path == HEIGHTMAP_FILE {
        "Sidecar named by `terrain.heightmap`: float32 little-endian heights, metres.".to_owned()
    } else if path == format!("{id}{ZIP_SUFFIX}") {
        "The AC1 export folder, files at the zip root. `physics.kn5` and `physics.surfacesIni` are paths inside it.".to_owned()
    } else if path == format!("{id}{SAVE_SUFFIX}") {
        "The save the packet was built from, aerial photo included. Opens in the editor.".to_owned()
    } else if document["aerialPhoto"]["file"].as_str() == Some(path) {
        "The aerial photo the track was traced over, named by `aerialPhoto`.".to_owned()
    } else {
        "The schema the contract document follows.".to_owned()
    }
}

#[cfg(test)]
mod tests;
