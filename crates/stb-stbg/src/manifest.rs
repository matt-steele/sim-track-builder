//! The `.stbg` manifest as typed data, mirroring `docs/stbg/0.3.0/manifest.schema.json`.
//!
//! Every struct refuses unknown fields, so a misspelt key fails to parse with the key named
//! (STBG-FR-8). Rules a schema cannot express live in [`crate::check`].

mod content;
mod foliage;
mod ground;
mod lap;
mod look;
mod post;
mod road;
mod world;

pub use content::{
    InstanceSet, LodGroup, MapSlot, Material, MaterialClass, Mesh, MeshRole, Param, Surface,
};
pub use foliage::{Foliage, FoliageMaterial};
pub use ground::Ground;
pub use lap::{Camera, Gate, GateKind, LineSample, RacingLine, Spawn, SpawnKind, Timing};
pub use look::{Fog, GiMode, Grass, Lighting, Sky, SkyKind, Terrain, Vegetation};
pub use post::{PostLook, SsaoQuality, Tonemap, Water};
pub use road::RoadSurface;
pub use world::{Chunk, Generator, Track, World};

use serde::{Deserialize, Serialize};

/// A world position in metres (f64; STBG-3).
pub type WorldPos = [f64; 3];
/// A chunk-local position or offset in metres (float32, as the runtime holds it).
pub type LocalPos = [f32; 3];

/// The whole manifest (`manifest.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Always [`crate::FORMAT_NAME`].
    pub format: String,
    /// Semver of the format spec the package follows.
    pub format_version: String,
    /// Oldest runtime add-on version that reads the package.
    pub min_runtime_version: String,
    /// The tool that wrote it.
    pub generator: Generator,
    /// Which track this is.
    pub track: Track,
    /// Units, axes, extent and chunk grid.
    pub world: World,
    /// The chunk origins geometry is relative to.
    pub chunks: Vec<Chunk>,
    /// Physics surfaces.
    pub surfaces: Vec<Surface>,
    /// Materials as intent.
    pub materials: Vec<Material>,
    /// Render and collision meshes.
    pub meshes: Vec<Mesh>,
    /// LOD switch distances.
    pub lod_groups: Vec<LodGroup>,
    /// Instance buffers per species and chunk.
    pub instances: Vec<InstanceSet>,
    /// The racing line, by distance along the lap.
    pub racing_line: RacingLine,
    /// Timing gates.
    pub timing: Timing,
    /// Grid, pit and hotlap spawn points.
    pub spawns: Vec<Spawn>,
    /// Trackside cameras.
    pub cameras: Vec<Camera>,
    /// Sky, sun, fog and exposure.
    pub lighting: Lighting,
    /// Heightfield terrain, when the track has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terrain: Option<Terrain>,
    /// The road heightfield and surface map in track space, when the track has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub road_surface: Option<RoadSurface>,
    /// Grass maps, when the track has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vegetation: Option<Vegetation>,
}

impl Manifest {
    /// Parses manifest JSON.
    ///
    /// # Errors
    /// The parser's message, which names the bad field and its line and column.
    pub fn parse(json: &str) -> Result<Self, String> {
        // serde_json's message already names the field ("unknown field `x`", "missing field `y`").
        serde_json::from_str(json).map_err(|e| e.to_string())
    }

    /// Writes the manifest as pretty-printed JSON with a final newline.
    ///
    /// # Panics
    /// Never in practice: every field is plain data that serialises.
    #[must_use]
    pub fn to_json(&self) -> String {
        // Plain structs with string keys always serialise.
        let mut text = serde_json::to_string_pretty(self).expect("manifest serialises");
        text.push('\n');
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::example_json;

    #[test]
    fn parse_reads_the_published_example_and_to_json_round_trips_it() {
        let manifest = Manifest::parse(&example_json()).expect("example parses");
        assert_eq!(manifest.track.id, "minimal_oval");
        assert_eq!(
            Manifest::parse(&manifest.to_json()).expect("round trip"),
            manifest
        );
        assert!(manifest.to_json().ends_with("}\n"));
    }

    #[test]
    fn parse_names_an_unknown_or_missing_field() {
        let typo = example_json().replace("\"chunk_size_m\"", "\"chunk_sise_m\"");
        assert!(Manifest::parse(&typo).unwrap_err().contains("chunk_sise_m"));
        let unknown_class =
            example_json().replace("\"class\": \"asphalt\"", "\"class\": \"tarmac\"");
        assert!(
            Manifest::parse(&unknown_class)
                .unwrap_err()
                .contains("tarmac")
        );
    }
}
