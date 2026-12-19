//! The handoff folder: what headless Blender writes and the `.stbg` packager reads
//! (STBG-22; spec in `docs/stbg/handoff/HANDOFF.md`).
//!
//! The handoff holds everything the package holds, in **world space and object space**:
//! meshes are glTF files in their own local frame with an f64 world `position`, instances are
//! f64 world transforms, and lap data is already the manifest's own shape. Choosing chunks,
//! rebasing to chunk-local float32 and writing `manifest.json` is the packager's job
//! ([`crate::pack`]), so Blender never has to know the chunk grid.

mod placed;
mod transforms;

pub use placed::{PlacedInstances, PlacedMesh};
pub use transforms::{WorldTransform, decode_world_transforms, encode_world_transforms};

use serde::{Deserialize, Serialize};

use crate::manifest::{
    Camera, Generator, Lighting, LodGroup, Material, RacingLine, RoadSurface, Spawn, Surface,
    Terrain, Timing, Track, Vegetation, World,
};
use crate::version::{Version, check_readable};

/// The handoff's `handoff_format` value.
pub const HANDOFF_FORMAT: &str = "stbg-handoff";
/// The handoff spec version this crate reads.
pub const HANDOFF_VERSION: &str = "0.1.0";
/// [`HANDOFF_VERSION`] as a number, compared with a folder's `handoff_version`.
const SUPPORTED: Version = Version {
    major: 0,
    minor: 1,
    patch: 0,
};
/// The handoff document's file name, at the folder's root.
pub const HANDOFF_FILE: &str = "handoff.json";
/// The largest handoff document read, so a hostile file cannot exhaust memory.
pub const MAX_HANDOFF_BYTES: u64 = 256 * 1024 * 1024;

/// The whole handoff document (`handoff.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handoff {
    /// Always [`HANDOFF_FORMAT`].
    pub handoff_format: String,
    /// Semver of the handoff spec the folder follows.
    pub handoff_version: String,
    /// The tool that wrote the handoff (headless Blender and its add-on).
    pub generator: Generator,
    /// Which track this is.
    pub track: Track,
    /// Units, axes, extent and the chunk size the packager grids by.
    pub world: World,
    /// Physics surfaces.
    pub surfaces: Vec<Surface>,
    /// Materials as intent.
    pub materials: Vec<Material>,
    /// LOD switch distances.
    pub lod_groups: Vec<LodGroup>,
    /// Meshes in object space with an f64 world position.
    pub meshes: Vec<PlacedMesh>,
    /// Instance sets in world space.
    pub instances: Vec<PlacedInstances>,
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
    /// The road heightfield and surface map, when the track has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub road_surface: Option<RoadSurface>,
    /// Grass maps, when the track has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vegetation: Option<Vegetation>,
}

impl Handoff {
    /// Parses handoff JSON and checks its format name and version.
    ///
    /// # Errors
    /// The parser's message (it names the bad field), or why the format or version is wrong.
    pub fn parse(json: &str) -> Result<Self, String> {
        // serde_json's message already names the field ("unknown field `x`").
        let handoff: Self = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if handoff.handoff_format != HANDOFF_FORMAT {
            return Err(format!(
                "handoff_format is {:?}, expected {HANDOFF_FORMAT:?}",
                handoff.handoff_format
            ));
        }
        // Same major version, and not newer than the spec this crate knows.
        let found = Version::parse(&handoff.handoff_version)
            .map_err(|e| format!("handoff_version: {e}"))?;
        check_readable(found, SUPPORTED).map_err(|e| format!("handoff_version: {e}"))?;
        Ok(handoff)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::example_handoff;

    /// The example handoff as JSON text.
    fn json() -> String {
        serde_json::to_string_pretty(&example_handoff(1)).expect("serialises")
    }

    #[test]
    fn the_supported_version_is_the_published_one() {
        assert_eq!(SUPPORTED.to_string(), HANDOFF_VERSION);
    }

    #[test]
    fn parse_reads_what_the_example_serialises_to() {
        assert_eq!(Handoff::parse(&json()).expect("parses"), example_handoff(1));
    }

    #[test]
    fn parse_names_a_typo_a_wrong_format_and_an_unreadable_version() {
        let typo = json().replace("\"position\"", "\"postion\"");
        assert!(Handoff::parse(&typo).unwrap_err().contains("postion"));
        let other = json().replace("\"stbg-handoff\"", "\"kn5\"");
        assert!(
            Handoff::parse(&other)
                .unwrap_err()
                .contains("handoff_format")
        );
        let newer = json().replace(
            "\"handoff_version\": \"0.1.0\"",
            "\"handoff_version\": \"0.2.0\"",
        );
        assert!(
            Handoff::parse(&newer)
                .unwrap_err()
                .contains("handoff_version")
        );
        let junk = json().replace(
            "\"handoff_version\": \"0.1.0\"",
            "\"handoff_version\": \"x\"",
        );
        assert!(
            Handoff::parse(&junk)
                .unwrap_err()
                .contains("handoff_version")
        );
    }
}
