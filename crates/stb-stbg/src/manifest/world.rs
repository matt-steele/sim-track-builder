//! Manifest parts that say what the package is and where its geometry sits.

use serde::{Deserialize, Serialize};

use super::{LocalPos, WorldPos};

/// The tool that wrote the package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generator {
    /// Tool name, such as `stbg-tool`.
    pub name: String,
    /// Tool version.
    pub version: String,
}

/// Which track this is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    /// Track id, `[a-z0-9_]`, the same id as the kn5 package.
    pub id: String,
    /// Display name.
    pub name: String,
    /// A closed lap (circuit) rather than point to point.
    pub closed: bool,
    /// Racing line length in metres.
    pub length_m: f64,
}

/// Units, axes, extent limit and chunk grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    /// Always `metres`.
    pub units: String,
    /// Always `+y`.
    pub up_axis: String,
    /// Extent limit on X and Z in metres ([`crate::EXTENT_LIMIT_M`]).
    pub extent_limit_m: f64,
    /// Side of a chunk's square in metres.
    pub chunk_size_m: f64,
    /// How far chunk-local geometry may sit above or below its chunk origin.
    pub max_local_height_m: f64,
}

/// One chunk: an f64 origin that its float32 geometry is relative to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chunk {
    /// `x<i>_z<k>`, its square on the chunk grid.
    pub id: String,
    /// World position of the origin: the square's centre, at a reference height.
    pub origin: WorldPos,
    /// Chunk-local minimum of everything in the chunk.
    pub bounds_min: LocalPos,
    /// Chunk-local maximum of everything in the chunk.
    pub bounds_max: LocalPos,
}
